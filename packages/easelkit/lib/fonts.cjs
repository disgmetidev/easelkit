'use strict';

const fs = require('node:fs');
const native = require('./native.cjs');
const { fail } = require('./errors.cjs');

function toBuffer(data) {
  if (Buffer.isBuffer(data)) return data;
  if (data instanceof Uint8Array) return Buffer.from(data.buffer, data.byteOffset, data.byteLength);
  if (data instanceof ArrayBuffer) return Buffer.from(data);
  throw fail('ERR_INVALID_ARGUMENT', 'font data must be a Buffer, Uint8Array or ArrayBuffer', TypeError);
}

function readFont(path) {
  try {
    return fs.readFileSync(path);
  } catch (cause) {
    const err = fail('ERR_FONT_LOAD', `cannot read font ${path}: ${cause.code ?? cause.message}`);
    err.cause = cause;
    throw err;
  }
}

function weightValue(weight) {
  if (weight === undefined) return undefined;
  if (weight === 'normal') return 400;
  if (weight === 'bold') return 700;
  const n = Number(weight);
  if (!Number.isFinite(n) || n < 1 || n > 1000) {
    throw fail('ERR_INVALID_ARGUMENT', `invalid font weight ${String(weight)}`, TypeError);
  }
  return Math.round(n);
}

function italicValue(style) {
  if (style === undefined) return undefined;
  if (style === 'normal') return false;
  if (style === 'italic' || style === 'oblique') return true;
  throw fail('ERR_INVALID_ARGUMENT', `invalid font style ${String(style)}`, TypeError);
}

const GlobalFonts = {
  /** Registers font data. `family` replaces the name stored in the file. Returns the family names. */
  register(data, family, { weight, style } = {}) {
    return native.registerFontData(toBuffer(data), family === undefined ? undefined : String(family), weightValue(weight), italicValue(style));
  },

  registerFromPath(path, family, options) {
    return GlobalFonts.register(readFont(path), family, options);
  },

  /** Loads every font file found under the directory. Returns the number of faces added. */
  loadFontsFromDir(dir) {
    return native.loadFontsDir(String(dir));
  },

  /** Loads the fonts installed on the machine. Nothing is loaded unless this is called. */
  loadSystemFonts() {
    return native.loadSystemFonts();
  },

  has(family) {
    return native.hasFont(String(family));
  },

  get families() {
    return native.fontFamilies().map(({ family, faces }) => ({
      family,
      styles: faces.map((f) => ({ weight: f.weight, style: f.style, width: f.stretch })),
    }));
  },

  clear() {
    native.clearFonts();
  },
};

// node-canvas signature: registerFont(path, { family, weight, style }).
function registerFont(path, properties = {}) {
  if (properties === null || typeof properties !== 'object' || properties.family === undefined) {
    throw fail('ERR_INVALID_ARGUMENT', 'registerFont requires { family }', TypeError);
  }
  GlobalFonts.registerFromPath(path, properties.family, { weight: properties.weight, style: properties.style });
}

function deregisterAllFonts() {
  GlobalFonts.clear();
}

module.exports = { GlobalFonts, registerFont, deregisterAllFonts };
