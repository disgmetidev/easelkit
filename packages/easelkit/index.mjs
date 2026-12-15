import { createRequire } from 'node:module';

const lib = createRequire(import.meta.url)('./index.cjs');

export const {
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
  platform,
} = lib;
export default lib;
