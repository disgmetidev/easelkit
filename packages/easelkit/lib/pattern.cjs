'use strict';

const { NativePattern } = require('./native.cjs');
const { matrixOf } = require('./geometry.cjs');

class CanvasPattern {
  constructor(native) {
    Object.defineProperty(this, '_n', { value: native });
  }

  /** Accepts a DOMMatrix or a matrix-like object; the pattern keeps using the latest value. */
  setTransform(transform) {
    this._n.setTransform(...(transform === undefined ? [1, 0, 0, 1, 0, 0] : matrixOf(transform)));
  }

  static fromBitmap(bitmap, repetition) {
    return new CanvasPattern(NativePattern.fromBitmap(bitmap, repetition));
  }

  static fromCanvas(canvas, repetition) {
    return new CanvasPattern(NativePattern.fromCanvas(canvas, repetition));
  }
}

module.exports = { CanvasPattern };
