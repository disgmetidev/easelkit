'use strict';

const { NativePath } = require('./native.cjs');
const { fail } = require('./errors.cjs');
const { matrixOf } = require('./geometry.cjs');

function cornerRadii(radii) {
  const list = Array.isArray(radii) ? radii.map(Number) : [Number(radii)];
  if (list.length < 1 || list.length > 4 || list.some((r) => Number.isNaN(r))) {
    throw fail('ERR_INVALID_ARGUMENT', 'roundRect radii must be a number or an array of one to four numbers', TypeError);
  }
  switch (list.length) {
    case 1: return [list[0], list[0], list[0], list[0]];
    case 2: return [list[0], list[1], list[0], list[1]];
    case 3: return [list[0], list[1], list[2], list[1]];
    default: return list;
  }
}

/** A path that is not tied to a canvas. Coordinates are in user space and the current transform is applied when it is drawn. */
class Path2D {
  constructor(source) {
    let native;
    if (source === undefined) native = new NativePath();
    else if (source instanceof Path2D) native = NativePath.fromPath(source._n);
    else if (typeof source === 'string') native = NativePath.fromSvg(source);
    else throw fail('ERR_INVALID_ARGUMENT', 'Path2D expects a Path2D, SVG path data or nothing', TypeError);
    Object.defineProperty(this, '_n', { value: native });
  }

  addPath(path, transform) {
    if (!(path instanceof Path2D)) throw fail('ERR_INVALID_ARGUMENT', 'addPath expects a Path2D', TypeError);
    const m = transform === undefined ? [1, 0, 0, 1, 0, 0] : matrixOf(transform);
    this._n.addPath(path._n, ...m);
  }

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
}

module.exports = { Path2D, cornerRadii };
