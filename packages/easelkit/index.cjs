'use strict';

const { Canvas, createCanvas } = require('./lib/canvas.cjs');
const { CanvasRenderingContext2D, TextMetrics } = require('./lib/context.cjs');
const { Image, loadImage } = require('./lib/image.cjs');
const { GlobalFonts, registerFont, deregisterAllFonts } = require('./lib/fonts.cjs');
const { CanvasGradient } = require('./lib/gradient.cjs');
const { CanvasPattern } = require('./lib/pattern.cjs');
const { DOMMatrix, DOMPoint } = require('./lib/geometry.cjs');
const { ImageData } = require('./lib/imagedata.cjs');
const { Path2D } = require('./lib/path2d.cjs');
const { platformKey } = require('./lib/native.cjs');
const { version } = require('./package.json');

module.exports = {
  createCanvas,
  Canvas,
  CanvasRenderingContext2D,
  CanvasGradient,
  CanvasPattern,
  DOMMatrix,
  DOMPoint,
  ImageData,
  Path2D,
  TextMetrics,
  Image,
  loadImage,
  GlobalFonts,
  registerFont,
  deregisterAllFonts,
  version,
  platform: platformKey(),
};
