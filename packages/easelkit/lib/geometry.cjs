'use strict';

const { fail, notSupported } = require('./errors.cjs');

const ID = [1, 0, 0, 1, 0, 0];

function mul(m, o) {
  return [
    m[0] * o[0] + m[2] * o[1],
    m[1] * o[0] + m[3] * o[1],
    m[0] * o[2] + m[2] * o[3],
    m[1] * o[2] + m[3] * o[3],
    m[0] * o[4] + m[2] * o[5] + m[4],
    m[1] * o[4] + m[3] * o[5] + m[5],
  ];
}

function invert(m) {
  const det = m[0] * m[3] - m[1] * m[2];
  if (det === 0 || !Number.isFinite(det)) return null;
  return [
    m[3] / det,
    -m[1] / det,
    -m[2] / det,
    m[0] / det,
    (m[2] * m[5] - m[3] * m[4]) / det,
    (m[1] * m[4] - m[0] * m[5]) / det,
  ];
}

const translation = (x, y) => [1, 0, 0, 1, x, y];
const scaling = (x, y) => [x, 0, 0, y, 0, 0];
const rotation = (rad) => {
  const s = Math.sin(rad);
  const c = Math.cos(rad);
  return [c, s, -s, c, 0, 0];
};

const num = (v, fallback) => (v === undefined ? fallback : Number(v));

const THREE_D = ['m13', 'm14', 'm23', 'm24', 'm31', 'm32', 'm34', 'm43'];
const THREE_D_IDENTITY = { m13: 0, m14: 0, m23: 0, m24: 0, m31: 0, m32: 0, m33: 1, m34: 0, m43: 0, m44: 1 };

function angleToRadians(text) {
  const match = /^(-?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?)(deg|grad|rad|turn)?$/i.exec(text.trim());
  if (!match) return null;
  const value = Number(match[1]);
  switch ((match[2] ?? 'rad').toLowerCase()) {
    case 'deg': return (value * Math.PI) / 180;
    case 'grad': return (value * Math.PI) / 200;
    case 'turn': return value * 2 * Math.PI;
    default:
      // A bare number is only valid for zero.
      return match[2] === undefined && value !== 0 ? null : value;
  }
}

function lengthPx(text) {
  const match = /^(-?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?)(px)?$/i.exec(text.trim());
  if (!match) return null;
  const value = Number(match[1]);
  return match[2] === undefined && value !== 0 ? null : value;
}

function plain(text) {
  const n = Number(text.trim());
  return text.trim() === '' || Number.isNaN(n) ? null : n;
}

// Parses a CSS transform list made of 2D functions. Returns null if anything is not understood.
function parseTransformList(text) {
  const source = text.trim();
  if (source === '' || source.toLowerCase() === 'none') return ID.slice();
  const pattern = /\s*([a-zA-Z0-9]+)\(([^)]*)\)\s*/y;
  let result = ID.slice();
  let pos = 0;
  while (pos < source.length) {
    pattern.lastIndex = pos;
    const m = pattern.exec(source);
    if (!m) return null;
    pos = pattern.lastIndex;
    const name = m[1].toLowerCase();
    const args = m[2].split(',').map((s) => s.trim());
    if (args.length === 1 && args[0] === '') args.length = 0;
    const nums = (parse, min, max) => {
      if (args.length < min || args.length > max) return null;
      const out = args.map(parse);
      return out.includes(null) ? null : out;
    };
    let step = null;
    let v;
    switch (name) {
      case 'matrix': if ((v = nums(plain, 6, 6))) step = v; break;
      case 'translate': if ((v = nums(lengthPx, 1, 2))) step = translation(v[0], v[1] ?? 0); break;
      case 'translatex': if ((v = nums(lengthPx, 1, 1))) step = translation(v[0], 0); break;
      case 'translatey': if ((v = nums(lengthPx, 1, 1))) step = translation(0, v[0]); break;
      case 'scale': if ((v = nums(plain, 1, 2))) step = scaling(v[0], v[1] ?? v[0]); break;
      case 'scalex': if ((v = nums(plain, 1, 1))) step = scaling(v[0], 1); break;
      case 'scaley': if ((v = nums(plain, 1, 1))) step = scaling(1, v[0]); break;
      case 'rotate': if ((v = nums(angleToRadians, 1, 1))) step = rotation(v[0]); break;
      case 'skewx': if ((v = nums(angleToRadians, 1, 1))) step = [1, 0, Math.tan(v[0]), 1, 0, 0]; break;
      case 'skewy': if ((v = nums(angleToRadians, 1, 1))) step = [1, Math.tan(v[0]), 0, 1, 0, 0]; break;
      case 'skew': if ((v = nums(angleToRadians, 1, 2))) step = [1, Math.tan(v[1] ?? 0), Math.tan(v[0]), 1, 0, 0]; break;
      default: return null;
    }
    if (step === null) return null;
    result = mul(result, step);
  }
  return result;
}

function format(n) {
  return Object.is(n, -0) ? '0' : String(n);
}

class DOMPoint {
  constructor(x = 0, y = 0, z = 0, w = 1) {
    this.x = Number(x);
    this.y = Number(y);
    this.z = Number(z);
    this.w = Number(w);
  }

  static fromPoint(p = {}) {
    return new DOMPoint(p.x, p.y, p.z, p.w);
  }

  toJSON() {
    return { x: this.x, y: this.y, z: this.z, w: this.w };
  }
}

/**
 * 2D transformation matrix with the DOMMatrix interface. The 3D members exist and read as an
 * identity; operations that need a real third dimension throw instead of being approximated.
 */
class DOMMatrix {
  constructor(init) {
    Object.defineProperty(this, '_m', { value: ID.slice(), writable: true });
    if (init === undefined || init === null) return;
    if (typeof init === 'string') {
      const parsed = parseTransformList(init);
      if (!parsed) throw fail('ERR_INVALID_ARGUMENT', `cannot parse transform list ${JSON.stringify(init)}`, SyntaxError);
      this._m = parsed;
      return;
    }
    const list = typeof init === 'object' && init.length !== undefined ? Array.from(init, Number) : null;
    if (list && list.length === 6) {
      this._m = list;
    } else if (list && list.length === 16) {
      const [m11, m12, m13, m14, m21, m22, m23, m24, m31, m32, m33, m34, m41, m42, m43, m44] = list;
      const extra = { m13, m14, m23, m24, m31, m32, m33, m34, m43, m44 };
      for (const [key, value] of Object.entries(extra)) {
        if (value !== THREE_D_IDENTITY[key]) throw notSupported(`DOMMatrix with a non-trivial ${key} (3D transforms)`);
      }
      this._m = [m11, m12, m21, m22, m41, m42];
    } else {
      throw fail('ERR_INVALID_ARGUMENT', 'DOMMatrix expects a transform string or an array of 6 or 16 numbers', TypeError);
    }
  }

  static fromMatrix(other = {}) {
    const m = new DOMMatrix();
    m._m = matrixOf(other);
    return m;
  }

  static fromFloat32Array(array) {
    return new DOMMatrix(array);
  }

  static fromFloat64Array(array) {
    return new DOMMatrix(array);
  }

  get a() { return this._m[0]; }
  set a(v) { this._m[0] = Number(v); }
  get b() { return this._m[1]; }
  set b(v) { this._m[1] = Number(v); }
  get c() { return this._m[2]; }
  set c(v) { this._m[2] = Number(v); }
  get d() { return this._m[3]; }
  set d(v) { this._m[3] = Number(v); }
  get e() { return this._m[4]; }
  set e(v) { this._m[4] = Number(v); }
  get f() { return this._m[5]; }
  set f(v) { this._m[5] = Number(v); }

  get m11() { return this._m[0]; }
  set m11(v) { this._m[0] = Number(v); }
  get m12() { return this._m[1]; }
  set m12(v) { this._m[1] = Number(v); }
  get m21() { return this._m[2]; }
  set m21(v) { this._m[2] = Number(v); }
  get m22() { return this._m[3]; }
  set m22(v) { this._m[3] = Number(v); }
  get m41() { return this._m[4]; }
  set m41(v) { this._m[4] = Number(v); }
  get m42() { return this._m[5]; }
  set m42(v) { this._m[5] = Number(v); }

  get is2D() { return true; }
  get isIdentity() { return this._m.every((v, i) => v === ID[i]); }

  _flat() {
    const [a, b, c, d, e, f] = this._m;
    return [a, b, 0, 0, c, d, 0, 0, 0, 0, 1, 0, e, f, 0, 1];
  }

  toFloat64Array() { return Float64Array.from(this._flat()); }
  toFloat32Array() { return Float32Array.from(this._flat()); }

  toString() {
    if (!this._m.every(Number.isFinite)) {
      throw fail('ERR_INVALID_ARGUMENT', 'cannot serialize a matrix with non-finite values', Error);
    }
    return `matrix(${this._m.map(format).join(', ')})`;
  }

  toJSON() {
    const [a, b, c, d, e, f] = this._m;
    return {
      a, b, c, d, e, f,
      m11: a, m12: b, m13: 0, m14: 0, m21: c, m22: d, m23: 0, m24: 0,
      m31: 0, m32: 0, m33: 1, m34: 0, m41: e, m42: f, m43: 0, m44: 1,
      is2D: true, isIdentity: this.isIdentity,
    };
  }

  _derive(next) {
    const m = new DOMMatrix();
    m._m = next;
    return m;
  }

  multiply(other) { return this._derive(mul(this._m, matrixOf(other))); }
  multiplySelf(other) { this._m = mul(this._m, matrixOf(other)); return this; }
  preMultiplySelf(other) { this._m = mul(matrixOf(other), this._m); return this; }

  translate(tx = 0, ty = 0, tz = 0) { return this._derive(mul(this._m, translateOf(tx, ty, tz))); }
  translateSelf(tx = 0, ty = 0, tz = 0) { this._m = mul(this._m, translateOf(tx, ty, tz)); return this; }

  scale(sx = 1, sy, sz = 1, ox = 0, oy = 0, oz = 0) { return this._derive(mul(this._m, scaleOf(sx, sy, sz, ox, oy, oz))); }
  scaleSelf(sx = 1, sy, sz = 1, ox = 0, oy = 0, oz = 0) { this._m = mul(this._m, scaleOf(sx, sy, sz, ox, oy, oz)); return this; }
  scaleNonUniform(sx = 1, sy = 1) { return this.scale(sx, sy); }
  scale3d(scale = 1, ox = 0, oy = 0, oz = 0) { return this.scale(scale, scale, scale, ox, oy, oz); }
  scale3dSelf(scale = 1, ox = 0, oy = 0, oz = 0) { return this.scaleSelf(scale, scale, scale, ox, oy, oz); }

  rotate(rx = 0, ry, rz) { return this._derive(mul(this._m, rotateOf(rx, ry, rz))); }
  rotateSelf(rx = 0, ry, rz) { this._m = mul(this._m, rotateOf(rx, ry, rz)); return this; }

  rotateFromVector(x = 0, y = 0) { return this._derive(mul(this._m, rotateVector(x, y))); }
  rotateFromVectorSelf(x = 0, y = 0) { this._m = mul(this._m, rotateVector(x, y)); return this; }

  rotateAxisAngle(x = 0, y = 0, z = 0, angle = 0) { return this._derive(mul(this._m, axisAngle(x, y, z, angle))); }
  rotateAxisAngleSelf(x = 0, y = 0, z = 0, angle = 0) { this._m = mul(this._m, axisAngle(x, y, z, angle)); return this; }

  skewX(sx = 0) { return this._derive(mul(this._m, [1, 0, Math.tan((Number(sx) * Math.PI) / 180), 1, 0, 0])); }
  skewXSelf(sx = 0) { this._m = mul(this._m, [1, 0, Math.tan((Number(sx) * Math.PI) / 180), 1, 0, 0]); return this; }
  skewY(sy = 0) { return this._derive(mul(this._m, [1, Math.tan((Number(sy) * Math.PI) / 180), 0, 1, 0, 0])); }
  skewYSelf(sy = 0) { this._m = mul(this._m, [1, Math.tan((Number(sy) * Math.PI) / 180), 0, 1, 0, 0]); return this; }

  flipX() { return this._derive(mul(this._m, [-1, 0, 0, 1, 0, 0])); }
  flipY() { return this._derive(mul(this._m, [1, 0, 0, -1, 0, 0])); }

  inverse() { return this._derive(invert(this._m) ?? new Array(6).fill(NaN)); }
  invertSelf() { this._m = invert(this._m) ?? new Array(6).fill(NaN); return this; }

  setMatrixValue(text) {
    const parsed = parseTransformList(String(text));
    if (!parsed) throw fail('ERR_INVALID_ARGUMENT', `cannot parse transform list ${JSON.stringify(text)}`, SyntaxError);
    this._m = parsed;
    return this;
  }

  transformPoint(point = {}) {
    const x = num(point.x, 0);
    const y = num(point.y, 0);
    const [a, b, c, d, e, f] = this._m;
    return new DOMPoint(a * x + c * y + e, b * x + d * y + f, num(point.z, 0), num(point.w, 1));
  }
}

for (const key of THREE_D.concat(['m33', 'm44'])) {
  Object.defineProperty(DOMMatrix.prototype, key, {
    enumerable: true,
    get() { return THREE_D_IDENTITY[key]; },
    set(v) {
      if (Number(v) !== THREE_D_IDENTITY[key]) throw notSupported(`DOMMatrix.${key} other than ${THREE_D_IDENTITY[key]} (3D transforms)`);
    },
  });
}

function translateOf(tx, ty, tz) {
  if (Number(tz) !== 0) throw notSupported('DOMMatrix translation along z (3D transforms)');
  return translation(Number(tx), Number(ty));
}

function scaleOf(sx, sy, sz, ox, oy, oz) {
  if (Number(sz) !== 1 || Number(oz) !== 0) throw notSupported('DOMMatrix scaling along z (3D transforms)');
  const x = Number(sx);
  const y = sy === undefined ? x : Number(sy);
  return mul(mul(translation(Number(ox), Number(oy)), scaling(x, y)), translation(-Number(ox), -Number(oy)));
}

function rotateOf(rx, ry, rz) {
  if (ry === undefined && rz === undefined) return rotation((Number(rx) * Math.PI) / 180);
  if (Number(rx) !== 0 || Number(ry ?? 0) !== 0) throw notSupported('DOMMatrix rotation around the x or y axis (3D transforms)');
  return rotation((Number(rz ?? 0) * Math.PI) / 180);
}

function rotateVector(x, y) {
  x = Number(x);
  y = Number(y);
  return x === 0 && y === 0 ? ID.slice() : rotation(Math.atan2(y, x));
}

function axisAngle(x, y, z, angle) {
  if (Number(x) !== 0 || Number(y) !== 0) throw notSupported('DOMMatrix.rotateAxisAngle around an axis other than z (3D transforms)');
  const rad = (Number(angle) * Math.PI) / 180;
  return Number(z) === 0 ? ID.slice() : rotation(Number(z) > 0 ? rad : -rad);
}

/** Reads a DOMMatrix, a DOMMatrix2DInit-like object or a 6-number array into [a, b, c, d, e, f]. */
function matrixOf(init) {
  if (init instanceof DOMMatrix) return init._m.slice();
  if (init === null || typeof init !== 'object') {
    throw fail('ERR_INVALID_ARGUMENT', 'expected a DOMMatrix or a matrix-like object', TypeError);
  }
  const pick = (long, short, fallback) => {
    const a = init[long];
    const b = init[short];
    if (a !== undefined && b !== undefined && !Object.is(Number(a), Number(b))) {
      throw fail('ERR_INVALID_ARGUMENT', `${long} and ${short} disagree`, TypeError);
    }
    return Number(a ?? b ?? fallback);
  };
  for (const key of THREE_D) {
    if (init[key] !== undefined && Number(init[key]) !== 0) throw notSupported(`matrix member ${key} (3D transforms)`);
  }
  return [pick('a', 'm11', 1), pick('b', 'm12', 0), pick('c', 'm21', 0), pick('d', 'm22', 1), pick('e', 'm41', 0), pick('f', 'm42', 0)];
}

module.exports = { DOMMatrix, DOMPoint, matrixOf };
