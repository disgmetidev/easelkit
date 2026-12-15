// Stands in for lib/native.cjs in the browser build: the same classes, backed by the wasm module.
import { Buffer } from 'buffer';
import * as wasm from '../wasm/easelkit_wasm.js';

function unsupported(what) {
  const err = new Error(`${what} is not available in the browser build`);
  err.code = 'ERR_NOT_IMPLEMENTED';
  return err;
}

// The wasm side returns Uint8Array; the JS layer and the Node package hand out Buffer.
function asBuffer(proto, name) {
  const original = proto[name];
  proto[name] = function (...args) {
    const out = original.apply(this, args);
    return out instanceof Promise ? out.then(toBuffer) : toBuffer(out);
  };
}

function toBuffer(bytes) {
  return Buffer.from(bytes.buffer, bytes.byteOffset, bytes.byteLength);
}

for (const name of ['encodeSync', 'encode', 'documentSync', 'document']) asBuffer(wasm.NativeCanvas.prototype, name);
asBuffer(wasm.NativeContext.prototype, 'getImageData');

export const NativeBitmap = wasm.NativeBitmap;
export const NativeCanvas = wasm.NativeCanvas;
export const NativeContext = wasm.NativeContext;
export const NativeGradient = wasm.NativeGradient;
export const NativePattern = wasm.NativePattern;
export const NativePath = wasm.NativePath;
export const registerFontData = wasm.registerFontData;
export const clearFonts = wasm.clearFonts;
export const hasFont = wasm.hasFont;
export const fontFamilies = wasm.fontFamilies;
export const loadFontsDir = () => {
  throw unsupported('loading fonts from a directory');
};
export const loadSystemFonts = () => {
  throw unsupported('loading system fonts');
};
export const platformKey = () => 'wasm32';
