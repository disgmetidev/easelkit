'use strict';

const { NativeGradient } = require('./native.cjs');

class CanvasGradient {
  constructor(native) {
    Object.defineProperty(this, '_n', { value: native });
  }

  static linear(x0, y0, x1, y1) {
    return new CanvasGradient(NativeGradient.linear(+x0, +y0, +x1, +y1));
  }

  static radial(x0, y0, r0, x1, y1, r1) {
    return new CanvasGradient(NativeGradient.radial(+x0, +y0, +r0, +x1, +y1, +r1));
  }

  static conic(angle, x, y) {
    return new CanvasGradient(NativeGradient.conic(+angle, +x, +y));
  }

  addColorStop(offset, color) {
    this._n.addColorStop(+offset, String(color));
  }
}

module.exports = { CanvasGradient };
