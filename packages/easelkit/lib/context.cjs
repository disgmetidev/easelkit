'use strict';

const { CanvasGradient } = require('./gradient.cjs');
const { CanvasPattern } = require('./pattern.cjs');
const { DOMMatrix, matrixOf } = require('./geometry.cjs');
const { ImageData } = require('./imagedata.cjs');
const { Image } = require('./image.cjs');
const { Path2D, cornerRadii } = require('./path2d.cjs');
const { fail, notSupported, toDimension } = require('./errors.cjs');

class TextMetrics {
  constructor(v) {
    this.width = v[0];
    this.actualBoundingBoxLeft = v[1];
    this.actualBoundingBoxRight = v[2];
    this.fontBoundingBoxAscent = v[3];
    this.fontBoundingBoxDescent = v[4];
    this.actualBoundingBoxAscent = v[5];
    this.actualBoundingBoxDescent = v[6];
    this.emHeightAscent = v[7];
    this.emHeightDescent = v[8];
    this.hangingBaseline = v[9];
    this.alphabeticBaseline = v[10];
    this.ideographicBaseline = v[11];
  }
}

function pixelLength(value) {
  const match = /^\s*(-?(?:\d+\.?\d*|\.\d+))px\s*$/i.exec(String(value));
  return match ? Number(match[1]) : null;
}

function textArgs(text, x, y, maxWidth) {
  return [String(text), +x, +y, maxWidth === undefined ? undefined : +maxWidth];
}

// Properties that exist in the Web or node-canvas API but have no equivalent here.
// Reading gives the default; assigning throws instead of being ignored.
const UNSUPPORTED_PROPERTIES = {
  fontKerning: 'auto',
  fontStretch: 'normal',
  fontVariantCaps: 'normal',
  textRendering: 'auto',
  antialias: 'default',
  patternQuality: 'good',
  quality: 'good',
  textDrawingMode: 'path',
};

function int32(value, what) {
  const n = Number(value);
  if (!Number.isFinite(n)) throw fail('ERR_INVALID_ARGUMENT', `${what} must be a finite number`, TypeError);
  return Math.max(-2147483648, Math.min(2147483647, Math.trunc(n)));
}

function fillRuleOf(rule) {
  return rule === undefined ? 'nonzero' : String(rule);
}

function isCanvas(value) {
  return value && value._n && typeof value.getContext === 'function';
}

class CanvasRenderingContext2D {
  constructor(canvas, native) {
    Object.defineProperty(this, '_n', { value: native });
    Object.defineProperty(this, 'canvas', { value: canvas, enumerable: true });
    this._reset();
  }

  _reset() {
    this._fill = '#000000';
    this._stroke = '#000000';
    this._stack = [];
  }

  save() {
    this._n.save();
    this._stack.push([this._fill, this._stroke]);
  }

  restore() {
    this._n.restore();
    const saved = this._stack.pop();
    if (saved) [this._fill, this._stroke] = saved;
  }

  reset() {
    this._n.reset();
    this._reset();
  }

  isContextLost() {
    return false;
  }

  translate(x, y) { this._n.translate(+x, +y); }
  scale(x, y) { this._n.scale(+x, +y); }
  rotate(angle) { this._n.rotate(+angle); }
  transform(a, b, c, d, e, f) { this._n.transform(+a, +b, +c, +d, +e, +f); }
  resetTransform() { this._n.resetTransform(); }

  setTransform(a, b, c, d, e, f) {
    if (a === undefined) this._n.resetTransform();
    else if (a === null) throw fail('ERR_INVALID_ARGUMENT', 'setTransform expects numbers or a matrix', TypeError);
    else if (typeof a === 'object') this._n.setTransform(...matrixOf(a));
    else this._n.setTransform(+a, +b, +c, +d, +e, +f);
  }

  getTransform() { return new DOMMatrix(this._n.getTransform()); }

  beginPath() { this._n.beginPath(); }
  closePath() { this._n.closePath(); }
  moveTo(x, y) { this._n.moveTo(+x, +y); }
  lineTo(x, y) { this._n.lineTo(+x, +y); }
  quadraticCurveTo(cx, cy, x, y) { this._n.quadraticCurveTo(+cx, +cy, +x, +y); }
  bezierCurveTo(c1x, c1y, c2x, c2y, x, y) { this._n.bezierCurveTo(+c1x, +c1y, +c2x, +c2y, +x, +y); }
  arc(x, y, r, start, end, ccw = false) { this._n.arc(+x, +y, +r, +start, +end, !!ccw); }
  arcTo(x1, y1, x2, y2, r) { this._n.arcTo(+x1, +y1, +x2, +y2, +r); }
  ellipse(x, y, rx, ry, rot, start, end, ccw = false) {
    this._n.ellipse(+x, +y, +rx, +ry, +rot, +start, +end, !!ccw);
  }
  rect(x, y, w, h) { this._n.rect(+x, +y, +w, +h); }
  roundRect(x, y, w, h, radii = 0) { this._n.roundRect(+x, +y, +w, +h, cornerRadii(radii)); }

  fill(pathOrRule, rule) {
    if (pathOrRule instanceof Path2D) this._n.fillPath(pathOrRule._n, fillRuleOf(rule));
    else this._n.fill(fillRuleOf(pathOrRule));
  }

  stroke(path) {
    if (path === undefined) this._n.stroke();
    else if (path instanceof Path2D) this._n.strokePath(path._n);
    else throw fail('ERR_INVALID_ARGUMENT', 'stroke expects a Path2D or nothing', TypeError);
  }

  clip(pathOrRule, rule) {
    if (pathOrRule instanceof Path2D) this._n.clipPath(pathOrRule._n, fillRuleOf(rule));
    else this._n.clip(fillRuleOf(pathOrRule));
  }

  isPointInPath(first, ...rest) {
    if (first instanceof Path2D) {
      const [x, y, rule] = rest;
      return this._n.isPointInPath(first._n, +x, +y, fillRuleOf(rule));
    }
    const [y, rule] = rest;
    return this._n.isPointInCurrentPath(+first, +y, fillRuleOf(rule));
  }

  isPointInStroke(first, ...rest) {
    if (first instanceof Path2D) return this._n.isPointInStroke(first._n, +rest[0], +rest[1]);
    return this._n.isPointInCurrentStroke(+first, +rest[0]);
  }

  // New page on a pdf canvas; the size defaults to the canvas size. The drawing state carries over.
  addPage(width, height) {
    const size = (v, what) => (v === undefined ? undefined : toDimension(v, what));
    this._n.addPage(size(width, 'width'), size(height, 'height'));
  }

  fillRect(x, y, w, h) { this._n.fillRect(+x, +y, +w, +h); }
  strokeRect(x, y, w, h) { this._n.strokeRect(+x, +y, +w, +h); }
  clearRect(x, y, w, h) { this._n.clearRect(+x, +y, +w, +h); }

  createLinearGradient(x0, y0, x1, y1) { return CanvasGradient.linear(x0, y0, x1, y1); }
  createRadialGradient(x0, y0, r0, x1, y1, r1) { return CanvasGradient.radial(x0, y0, r0, x1, y1, r1); }
  createConicGradient(angle, x, y) { return CanvasGradient.conic(angle, x, y); }

  createPattern(image, repetition) {
    const rep = repetition === null || repetition === undefined ? 'repeat' : String(repetition);
    if (image instanceof Image) {
      if (!image._bitmap) {
        throw fail('ERR_IMAGE_NOT_LOADED', 'createPattern needs an image that finished loading successfully');
      }
      return CanvasPattern.fromBitmap(image._bitmap, rep);
    }
    if (isCanvas(image)) return CanvasPattern.fromCanvas(image._n, rep);
    throw fail('ERR_INVALID_ARGUMENT', 'createPattern source must be an Image or a Canvas', TypeError);
  }

  createImageData(first, second, settings) {
    if (first instanceof ImageData) return new ImageData(first.width, first.height);
    return new ImageData(first, second, settings);
  }

  getImageData(sx, sy, sw, sh, settings) {
    if (settings !== undefined && settings !== null && settings.colorSpace !== undefined && settings.colorSpace !== 'srgb') {
      throw notSupported(`colorSpace ${JSON.stringify(settings.colorSpace)} (only "srgb")`);
    }
    const x = int32(sx, 'sx');
    const y = int32(sy, 'sy');
    const w = int32(sw, 'sw');
    const h = int32(sh, 'sh');
    const bytes = this._n.getImageData(x, y, w, h);
    const width = Math.abs(w);
    const height = Math.abs(h);
    const exact = bytes.byteOffset === 0 && bytes.buffer.byteLength === bytes.length;
    const data = exact
      ? new Uint8ClampedArray(bytes.buffer)
      : new Uint8ClampedArray(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.length));
    return new ImageData(data, width, height);
  }

  putImageData(imageData, dx, dy, dirtyX, dirtyY, dirtyWidth, dirtyHeight) {
    if (!imageData || !(imageData.data instanceof Uint8ClampedArray)
        || !Number.isInteger(imageData.width) || !Number.isInteger(imageData.height)) {
      throw fail('ERR_INVALID_ARGUMENT', 'putImageData expects an ImageData', TypeError);
    }
    const x = int32(dx, 'dx');
    const y = int32(dy, 'dy');
    const bytes = Buffer.from(imageData.data.buffer, imageData.data.byteOffset, imageData.data.byteLength);
    if (dirtyX === undefined) {
      this._n.putImageData(bytes, imageData.width, imageData.height, x, y);
    } else {
      this._n.putImageData(
        bytes, imageData.width, imageData.height, x, y,
        int32(dirtyX, 'dirtyX'), int32(dirtyY, 'dirtyY'), int32(dirtyWidth, 'dirtyWidth'), int32(dirtyHeight, 'dirtyHeight'),
      );
    }
  }

  fillText(text, x, y, maxWidth) { this._n.fillText(...textArgs(text, x, y, maxWidth)); }
  strokeText(text, x, y, maxWidth) { this._n.strokeText(...textArgs(text, x, y, maxWidth)); }
  measureText(text) { return new TextMetrics(this._n.measureText(String(text))); }

  drawImage(image, ...args) {
    let source;
    let width;
    let height;
    if (image instanceof Image) {
      if (!image._bitmap) {
        throw fail('ERR_IMAGE_NOT_LOADED', 'drawImage needs an image that finished loading successfully');
      }
      source = (...a) => this._n.drawBitmap(image._bitmap, ...a);
      [width, height] = [image.width, image.height];
    } else if (isCanvas(image)) {
      source = (...a) => this._n.drawCanvas(image._n, ...a);
      [width, height] = [image.width, image.height];
    } else {
      throw fail('ERR_INVALID_ARGUMENT', 'drawImage source must be an Image or a Canvas', TypeError);
    }
    const n = args.map(Number);
    switch (n.length) {
      case 2: source(0, 0, width, height, n[0], n[1], width, height); break;
      case 4: source(0, 0, width, height, n[0], n[1], n[2], n[3]); break;
      case 8: source(...n); break;
      default:
        throw fail('ERR_INVALID_ARGUMENT', `drawImage takes 3, 5 or 9 arguments, got ${args.length + 1}`, TypeError);
    }
  }

  setLineDash(segments) {
    if (!Array.isArray(segments)) throw fail('ERR_INVALID_ARGUMENT', 'setLineDash expects an array of numbers', TypeError);
    this._n.setLineDash(segments.map(Number));
  }

  getLineDash() { return this._n.lineDash(); }

  get fillStyle() { return this._fill; }
  set fillStyle(value) {
    if (value instanceof CanvasGradient) {
      this._n.setFillGradient(value._n);
      this._fill = value;
      return;
    }
    if (value instanceof CanvasPattern) {
      this._n.setFillPattern(value._n);
      this._fill = value;
      return;
    }
    const normalized = this._n.setFillColor(String(value));
    if (normalized !== null) this._fill = normalized;
  }

  get strokeStyle() { return this._stroke; }
  set strokeStyle(value) {
    if (value instanceof CanvasGradient) {
      this._n.setStrokeGradient(value._n);
      this._stroke = value;
      return;
    }
    if (value instanceof CanvasPattern) {
      this._n.setStrokePattern(value._n);
      this._stroke = value;
      return;
    }
    const normalized = this._n.setStrokeColor(String(value));
    if (normalized !== null) this._stroke = normalized;
  }

  get font() { return this._n.font(); }
  set font(v) { this._n.setFont(String(v)); }
  get textAlign() { return this._n.textAlign(); }
  set textAlign(v) { this._n.setTextAlign(String(v)); }
  get textBaseline() { return this._n.textBaseline(); }
  set textBaseline(v) { this._n.setTextBaseline(String(v)); }
  get direction() { return this._n.direction(); }
  set direction(v) { this._n.setDirection(String(v)); }
  get letterSpacing() { return `${this._n.letterSpacing()}px`; }
  set letterSpacing(v) { const px = pixelLength(v); if (px !== null) this._n.setLetterSpacing(px); }
  get wordSpacing() { return `${this._n.wordSpacing()}px`; }
  set wordSpacing(v) { const px = pixelLength(v); if (px !== null) this._n.setWordSpacing(px); }
  get imageSmoothingEnabled() { return this._n.imageSmoothingEnabled(); }
  set imageSmoothingEnabled(v) { this._n.setImageSmoothingEnabled(!!v); }
  get imageSmoothingQuality() { return this._n.imageSmoothingQuality(); }
  set imageSmoothingQuality(v) { this._n.setImageSmoothingQuality(String(v)); }

  get shadowColor() { return this._n.shadowColor(); }
  set shadowColor(v) { this._n.setShadowColor(String(v)); }
  get shadowBlur() { return this._n.shadowBlur(); }
  set shadowBlur(v) { this._n.setShadowBlur(+v); }
  get shadowOffsetX() { return this._n.shadowOffsetX(); }
  set shadowOffsetX(v) { this._n.setShadowOffsetX(+v); }
  get shadowOffsetY() { return this._n.shadowOffsetY(); }
  set shadowOffsetY(v) { this._n.setShadowOffsetY(+v); }

  get filter() { return this._n.filter(); }
  set filter(v) {
    const text = String(v);
    if (/url\s*\(/i.test(text)) throw notSupported('filter url() references (SVG filters)');
    this._n.setFilter(text);
  }

  get lineWidth() { return this._n.lineWidth(); }
  set lineWidth(v) { this._n.setLineWidth(+v); }
  get lineCap() { return this._n.lineCap(); }
  set lineCap(v) { this._n.setLineCap(String(v)); }
  get lineJoin() { return this._n.lineJoin(); }
  set lineJoin(v) { this._n.setLineJoin(String(v)); }
  get miterLimit() { return this._n.miterLimit(); }
  set miterLimit(v) { this._n.setMiterLimit(+v); }
  get lineDashOffset() { return this._n.lineDashOffset(); }
  set lineDashOffset(v) { this._n.setLineDashOffset(+v); }
  get globalAlpha() { return this._n.globalAlpha(); }
  set globalAlpha(v) { this._n.setGlobalAlpha(+v); }
  get globalCompositeOperation() { return this._n.globalCompositeOperation(); }
  set globalCompositeOperation(v) { this._n.setGlobalCompositeOperation(String(v)); }
}

for (const [name, initial] of Object.entries(UNSUPPORTED_PROPERTIES)) {
  Object.defineProperty(CanvasRenderingContext2D.prototype, name, {
    enumerable: true,
    configurable: true,
    get() { return initial; },
    set() { throw notSupported(`CanvasRenderingContext2D.${name}`); },
  });
}

module.exports = { CanvasRenderingContext2D, TextMetrics };
