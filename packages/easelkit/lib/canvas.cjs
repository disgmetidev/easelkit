'use strict';

const { Readable } = require('node:stream');
const { NativeCanvas } = require('./native.cjs');
const { CanvasRenderingContext2D } = require('./context.cjs');
const { fail, withCode, toDimension } = require('./errors.cjs');

const FORMATS = {
  'image/png': 'png',
  png: 'png',
  'image/jpeg': 'jpeg',
  'image/jpg': 'jpeg',
  jpeg: 'jpeg',
  jpg: 'jpeg',
  raw: 'raw',
};

const VECTOR_MIME = { pdf: 'application/pdf', svg: 'image/svg+xml' };
const PDF_INFO_KEYS = ['title', 'author', 'subject', 'keywords', 'creator'];
const PDF_DATE_KEYS = ['creationDate', 'modDate'];

const DEFAULT_QUALITY = 0.75;
const DEFAULT_COMPRESSION = 6;
const STREAM_CHUNK = 64 * 1024;

function resolveFormat(mime = 'image/png') {
  const format = FORMATS[String(mime).toLowerCase()];
  if (!format) {
    throw fail('ERR_UNSUPPORTED_FORMAT', `cannot encode ${String(mime)}; supported: image/png, image/jpeg, raw`);
  }
  return format;
}

function unsupportedOptions(config, supported, defaults = {}) {
  for (const key of Object.keys(config)) {
    if (config[key] === undefined || supported.includes(key)) continue;
    if (key in defaults && defaults[key] === config[key]) continue;
    throw fail('ERR_UNSUPPORTED_OPTION', `encoding option "${key}" is not supported`);
  }
}

// SVG documents take no options; PDF documents take metadata.
function documentOptions(type, config) {
  if (config === undefined) return undefined;
  if (config === null || typeof config !== 'object') {
    throw fail('ERR_INVALID_ARGUMENT', 'document options must be an object', TypeError);
  }
  const out = {};
  for (const [key, value] of Object.entries(config)) {
    if (value === undefined) continue;
    if (type === 'pdf' && PDF_INFO_KEYS.includes(key)) {
      if (typeof value !== 'string') throw fail('ERR_INVALID_ARGUMENT', `${key} must be a string`, TypeError);
      out[key] = value;
    } else if (type === 'pdf' && PDF_DATE_KEYS.includes(key)) {
      if (!(value instanceof Date) || !Number.isFinite(value.getTime())) {
        throw fail('ERR_INVALID_ARGUMENT', `${key} must be a valid Date`, TypeError);
      }
      out[key] = value.getTime();
    } else {
      throw fail('ERR_UNSUPPORTED_OPTION', `${type} option "${key}" is not supported`);
    }
  }
  return out;
}

function encodeArgs(format, config = {}) {
  if (config === null || typeof config !== 'object') {
    throw fail('ERR_INVALID_ARGUMENT', 'encoding options must be an object', TypeError);
  }
  if (format === 'png') {
    unsupportedOptions(config, ['compressionLevel']);
    const level = config.compressionLevel ?? DEFAULT_COMPRESSION;
    if (!Number.isInteger(level) || level < 0 || level > 9) {
      throw fail('ERR_INVALID_ARGUMENT', 'compressionLevel must be an integer from 0 to 9', RangeError);
    }
    return [DEFAULT_QUALITY, level];
  }
  if (format === 'jpeg') {
    unsupportedOptions(config, ['quality'], { progressive: false, chromaSubsampling: true });
    const quality = config.quality ?? DEFAULT_QUALITY;
    if (typeof quality !== 'number' || !(quality >= 0 && quality <= 1)) {
      throw fail('ERR_INVALID_ARGUMENT', 'quality must be a number from 0 to 1', RangeError);
    }
    return [quality, DEFAULT_COMPRESSION];
  }
  unsupportedOptions(config, []);
  return [DEFAULT_QUALITY, DEFAULT_COMPRESSION];
}

// willReadFrequently and desynchronized are performance hints that may be ignored.
function checkContextOptions(options) {
  if (options === undefined || options === null) return;
  const { pixelFormat, alpha, colorSpace } = options;
  if (pixelFormat !== undefined && pixelFormat !== 'RGBA32') {
    throw fail('ERR_UNSUPPORTED_OPTION', `pixelFormat ${String(pixelFormat)} is not supported; only RGBA32 is available`);
  }
  if (alpha === false) throw fail('ERR_UNSUPPORTED_OPTION', 'contexts without an alpha channel are not supported');
  if (colorSpace !== undefined && colorSpace !== 'srgb') {
    throw fail('ERR_UNSUPPORTED_OPTION', `colorSpace ${String(colorSpace)} is not supported; only srgb is available`);
  }
}

class Canvas {
  constructor(width = 300, height = 150, type = 'image') {
    if (type !== 'image' && type !== 'pdf' && type !== 'svg') {
      throw fail('ERR_INVALID_ARGUMENT', `unknown canvas type ${String(type)}`, TypeError);
    }
    Object.defineProperty(this, '_type', { value: type });
    Object.defineProperty(this, '_n', {
      value: new NativeCanvas(toDimension(width, 'width'), toDimension(height, 'height'), type),
    });
    this._ctx = null;
  }

  get type() { return this._type; }

  get width() { return this._n.width; }
  set width(value) {
    this._resize(toDimension(value, 'width'), this._n.height);
  }

  get height() { return this._n.height; }
  set height(value) {
    this._resize(this._n.width, toDimension(value, 'height'));
  }

  get disposed() { return this._n.disposed; }

  _resize(width, height) {
    this._n.resize(width, height);
    if (this._ctx) this._ctx._reset();
  }

  getContext(kind, options) {
    if (kind !== '2d') return null;
    checkContextOptions(options);
    if (!this._ctx) this._ctx = new CanvasRenderingContext2D(this, this._n.createContext());
    else this._n.width; // throws if the canvas was disposed
    return this._ctx;
  }

  dispose() {
    this._n.dispose();
  }

  [Symbol.dispose]() {
    this.dispose();
  }

  // toBuffer(mime?, config?)  -> Buffer, encoded on the calling thread
  // toBuffer(callback, mime?, config?)  -> encoded on the thread pool
  toBuffer(...args) {
    if (typeof args[0] === 'function') {
      const [callback, mime, config] = args;
      this.encode(mime, config).then((buf) => callback(null, buf), (err) => callback(err));
      return undefined;
    }
    const [mime, config] = args;
    if (this._type !== 'image') return this._n.documentSync(this._documentOptions(mime, config));
    const format = resolveFormat(mime);
    const [quality, level] = encodeArgs(format, config);
    return this._n.encodeSync(format, quality, level);
  }

  // The mime type is optional on svg and pdf canvases, but if given it must match the canvas.
  _documentOptions(mime, config) {
    const want = VECTOR_MIME[this._type];
    if (mime !== undefined && String(mime).toLowerCase() !== want) {
      throw fail('ERR_UNSUPPORTED_FORMAT', `a ${this._type} canvas can only produce ${want}, not ${String(mime)}`);
    }
    return documentOptions(this._type, config);
  }

  async encode(mime, config) {
    if (this._type !== 'image') {
      const options = this._documentOptions(mime, config);
      try {
        return await this._n.document(options);
      } catch (err) {
        throw withCode(err);
      }
    }
    const format = resolveFormat(mime);
    const [quality, level] = encodeArgs(format, config);
    try {
      return await this._n.encode(format, quality, level);
    } catch (err) {
      throw withCode(err);
    }
  }

  toDataURL(...args) {
    if (typeof args[args.length - 1] === 'function') {
      const callback = args.pop();
      this._dataURL(args[0], args[1]).then((url) => callback(null, url), (err) => callback(err));
      return undefined;
    }
    if (this._type !== 'image') {
      return `data:${VECTOR_MIME[this._type]};base64,${this.toBuffer(args[0]).toString('base64')}`;
    }
    if (this.width === 0 || this.height === 0) return 'data:,';
    const [mime, quality] = args;
    const format = FORMATS[String(mime).toLowerCase()];
    const type = format === 'jpeg' ? 'image/jpeg' : 'image/png';
    const config = format === 'jpeg' && typeof quality === 'number' && quality >= 0 && quality <= 1 ? { quality } : {};
    return `data:${type};base64,${this.toBuffer(type, config).toString('base64')}`;
  }

  async _dataURL(mime, quality) {
    if (this._type !== 'image') {
      return `data:${VECTOR_MIME[this._type]};base64,${(await this.encode(mime)).toString('base64')}`;
    }
    if (this.width === 0 || this.height === 0) return 'data:,';
    const format = FORMATS[String(mime).toLowerCase()];
    const type = format === 'jpeg' ? 'image/jpeg' : 'image/png';
    const config = format === 'jpeg' && typeof quality === 'number' && quality >= 0 && quality <= 1 ? { quality } : {};
    return `data:${type};base64,${(await this.encode(type, config)).toString('base64')}`;
  }

  createPNGStream(config) {
    return this._stream('image/png', config);
  }

  createJPEGStream(config) {
    return this._stream('image/jpeg', config);
  }

  createPDFStream(config) {
    if (this._type !== 'pdf') {
      throw fail('ERR_UNSUPPORTED_FORMAT', 'createPDFStream is only available on pdf canvases');
    }
    return this._stream(VECTOR_MIME.pdf, config);
  }

  _stream(mime, config) {
    if (this._type !== 'image') this._documentOptions(mime, config);
    const promise = this.encode(mime, config);
    return Readable.from(
      (async function* () {
        const buf = await promise;
        for (let i = 0; i < buf.length; i += STREAM_CHUNK) yield buf.subarray(i, i + STREAM_CHUNK);
      })(),
    );
  }
}

function createCanvas(width, height, type) {
  return new Canvas(width, height, type);
}

module.exports = { Canvas, createCanvas };
