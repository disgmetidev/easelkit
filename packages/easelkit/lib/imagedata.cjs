'use strict';

const { fail, notSupported } = require('./errors.cjs');

const MAX_BYTES = 2 ** 31 - 1;

function dimension(value, name) {
  const n = Number(value);
  if (!Number.isFinite(n)) throw fail('ERR_INVALID_ARGUMENT', `ImageData ${name} must be a finite number`, TypeError);
  const t = Math.trunc(n);
  if (t <= 0) throw fail('ERR_INDEX_SIZE', `ImageData ${name} must be greater than zero`, RangeError);
  return t;
}

function checkSettings(settings) {
  if (settings === undefined) return;
  if (settings === null || typeof settings !== 'object') {
    throw fail('ERR_INVALID_ARGUMENT', 'ImageData settings must be an object', TypeError);
  }
  if (settings.colorSpace !== undefined && settings.colorSpace !== 'srgb') {
    throw notSupported(`ImageData colorSpace ${JSON.stringify(settings.colorSpace)} (only "srgb")`);
  }
  if (settings.pixelFormat !== undefined && settings.pixelFormat !== 'rgba-unorm8') {
    throw notSupported(`ImageData pixelFormat ${JSON.stringify(settings.pixelFormat)} (only "rgba-unorm8")`);
  }
}

/** Non-premultiplied RGBA pixels, 8 bits per channel. */
class ImageData {
  constructor(first, second, third, fourth) {
    let data;
    let width;
    let height;
    if (first instanceof Uint8ClampedArray) {
      data = first;
      if (data.length === 0 || data.length % 4 !== 0) {
        throw fail('ERR_INDEX_SIZE', 'the length of the ImageData array must be a non-zero multiple of 4', RangeError);
      }
      width = dimension(second, 'width');
      const rows = data.length / 4 / width;
      if (!Number.isInteger(rows)) {
        throw fail('ERR_INDEX_SIZE', 'the length of the ImageData array is not a multiple of 4 * width', RangeError);
      }
      height = third === undefined || (third !== null && typeof third === 'object') ? rows : dimension(third, 'height');
      if (height !== rows) throw fail('ERR_INDEX_SIZE', 'ImageData height does not match the array length', RangeError);
      checkSettings(third !== undefined && typeof third === 'object' ? third : fourth);
    } else {
      if (typeof first === 'object' && first !== null) {
        throw fail('ERR_INVALID_ARGUMENT', 'ImageData data must be a Uint8ClampedArray', TypeError);
      }
      width = dimension(first, 'width');
      height = dimension(second, 'height');
      checkSettings(third);
      if (width * height * 4 > MAX_BYTES) throw fail('ERR_INDEX_SIZE', `ImageData ${width}x${height} is too large`, RangeError);
      data = new Uint8ClampedArray(width * height * 4);
    }
    Object.defineProperties(this, {
      width: { value: width, enumerable: true },
      height: { value: height, enumerable: true },
      data: { value: data, enumerable: true },
      colorSpace: { value: 'srgb', enumerable: true },
      pixelFormat: { value: 'rgba-unorm8', enumerable: true },
    });
  }
}

module.exports = { ImageData };
