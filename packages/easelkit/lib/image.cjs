'use strict';

const fs = require('node:fs');
const { fileURLToPath } = require('node:url');
const { NativeBitmap } = require('./native.cjs');
const { fail, withCode } = require('./errors.cjs');

const MAX_DOWNLOAD_BYTES = 128 * 1024 * 1024;
const DEFAULT_TIMEOUT_MS = 30_000;

function decodeDataURI(uri) {
  const comma = uri.indexOf(',');
  if (comma < 0) throw fail('ERR_IMAGE_LOAD', 'malformed data URI: missing comma');
  const meta = uri.slice(5, comma);
  const body = uri.slice(comma + 1);
  if (/;base64$/i.test(meta)) return Buffer.from(body, 'base64');
  return Buffer.from(body.replace(/%([0-9a-f]{2})/gi, (_, h) => String.fromCharCode(parseInt(h, 16))), 'latin1');
}

async function download(url, options) {
  const { headers, signal } = options;
  let response;
  try {
    response = await fetch(url, { headers, signal: signal ?? AbortSignal.timeout(DEFAULT_TIMEOUT_MS) });
  } catch (cause) {
    const err = fail('ERR_IMAGE_LOAD', `cannot fetch ${url}: ${cause.cause?.code ?? cause.message}`);
    err.cause = cause;
    throw err;
  }
  if (!response.ok) throw fail('ERR_IMAGE_LOAD', `cannot fetch ${url}: HTTP ${response.status}`);
  const length = Number(response.headers.get('content-length'));
  if (length > MAX_DOWNLOAD_BYTES) throw fail('ERR_IMAGE_LOAD', `${url} is larger than ${MAX_DOWNLOAD_BYTES} bytes`);
  const bytes = Buffer.from(await response.arrayBuffer());
  if (bytes.length > MAX_DOWNLOAD_BYTES) throw fail('ERR_IMAGE_LOAD', `${url} is larger than ${MAX_DOWNLOAD_BYTES} bytes`);
  return bytes;
}

async function readFile(path) {
  try {
    return await fs.promises.readFile(path);
  } catch (cause) {
    const err = fail('ERR_IMAGE_LOAD', `cannot read ${path}: ${cause.code ?? cause.message}`);
    err.cause = cause;
    throw err;
  }
}

async function loadBytes(source, options) {
  if (Buffer.isBuffer(source)) return source;
  if (source instanceof Uint8Array) return Buffer.from(source.buffer, source.byteOffset, source.byteLength);
  if (source instanceof ArrayBuffer) return Buffer.from(source);
  if (typeof source !== 'string') {
    throw fail('ERR_INVALID_ARGUMENT', 'image source must be a path, URL, data URI, Buffer or Uint8Array', TypeError);
  }
  if (source === '') throw fail('ERR_IMAGE_LOAD', 'image source is empty');
  if (/^data:/i.test(source)) return decodeDataURI(source);
  if (/^https?:\/\//i.test(source)) return download(source, options);
  if (/^file:\/\//i.test(source)) return readFile(fileURLToPath(source));
  return readFile(source);
}

async function decode(bytes) {
  try {
    return await NativeBitmap.decode(bytes);
  } catch (err) {
    throw withCode(err);
  }
}

function checkOptions(options) {
  if (options === undefined) return {};
  if (options === null || typeof options !== 'object') {
    throw fail('ERR_INVALID_ARGUMENT', 'loadImage options must be an object', TypeError);
  }
  for (const key of Object.keys(options)) {
    if (key !== 'headers' && key !== 'signal') {
      throw fail('ERR_UNSUPPORTED_OPTION', `loadImage option "${key}" is not supported (supported: headers, signal)`);
    }
  }
  return options;
}

/**
 * Loads from a path, http(s) URL, file URL, data URI, Buffer or Uint8Array.
 * Loading is always asynchronous: onload and onerror never run inside the assignment to src.
 */
class Image {
  constructor() {
    this._bitmap = null;
    this._state = 'empty';
    this._src = '';
    this._token = 0;
    this._listeners = { load: new Set(), error: new Set() };
    this.onload = null;
    this.onerror = null;
  }

  get src() { return this._src; }
  set src(value) {
    this._start(value, {}).catch(() => {});
  }

  get complete() { return this._state !== 'loading'; }
  get width() { return this._bitmap ? this._bitmap.width : 0; }
  get height() { return this._bitmap ? this._bitmap.height : 0; }
  get naturalWidth() { return this.width; }
  get naturalHeight() { return this.height; }

  addEventListener(type, listener) {
    if (this._listeners[type]) this._listeners[type].add(listener);
  }

  removeEventListener(type, listener) {
    if (this._listeners[type]) this._listeners[type].delete(listener);
  }

  /** Resolves when the current source has loaded, rejects if it failed. */
  decode() {
    if (this._state === 'loaded') return Promise.resolve();
    if (this._state === 'error') return Promise.reject(this._error);
    if (this._state === 'empty') return Promise.reject(fail('ERR_IMAGE_LOAD', 'the image has no source'));
    return new Promise((resolve, reject) => {
      const done = () => { cleanup(); resolve(); };
      const failed = (err) => { cleanup(); reject(err); };
      const cleanup = () => {
        this.removeEventListener('load', done);
        this.removeEventListener('error', failed);
      };
      this.addEventListener('load', done);
      this.addEventListener('error', failed);
    });
  }

  async _start(value, options) {
    const token = ++this._token;
    this._bitmap = null;
    this._error = null;
    this._state = 'loading';
    this._src = typeof value === 'string' ? value : '[binary]';
    let bitmap;
    try {
      // Always yield once so a synchronous source (Buffer, data URI) is still asynchronous.
      await Promise.resolve();
      bitmap = await decode(await loadBytes(value, options));
    } catch (err) {
      if (token === this._token) {
        this._state = 'error';
        this._error = err;
        this._emit('error', err);
      }
      throw err;
    }
    if (token === this._token) {
      this._bitmap = bitmap;
      this._state = 'loaded';
      this._emit('load', { type: 'load', target: this });
    }
  }

  _emit(type, payload) {
    const handler = this[`on${type}`];
    const calls = [...(typeof handler === 'function' ? [handler] : []), ...this._listeners[type]];
    for (const fn of calls) {
      try {
        fn.call(this, payload);
      } catch (err) {
        process.nextTick(() => { throw err; });
      }
    }
  }
}

async function loadImage(source, options) {
  const image = new Image();
  await image._start(source, checkOptions(options));
  return image;
}

module.exports = { Image, loadImage };
