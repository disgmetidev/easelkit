/// <reference types="node" />
import type { Readable } from 'node:stream';

export type ErrorCode =
  | 'ERR_INVALID_SIZE'
  | 'ERR_EMPTY_CANVAS'
  | 'ERR_INVALID_COLOR'
  | 'ERR_INVALID_ARGUMENT'
  | 'ERR_INDEX_SIZE'
  | 'ERR_UNSUPPORTED_FORMAT'
  | 'ERR_UNSUPPORTED_OPTION'
  | 'ERR_ENCODE'
  | 'ERR_IMAGE_LOAD'
  | 'ERR_IMAGE_DECODE'
  | 'ERR_IMAGE_NOT_LOADED'
  | 'ERR_FONT_LOAD'
  | 'ERR_NO_FONTS'
  | 'ERR_CANVAS_DISPOSED'
  | 'ERR_NOT_IMPLEMENTED'
  | 'ERR_NATIVE_BINARY_NOT_FOUND';

/** Errors thrown by easelkit carry a `code` property. */
export interface EaselkitError extends Error {
  code: ErrorCode;
}

export type CanvasType = 'image' | 'svg' | 'pdf';
export type BufferMimeType = 'image/png' | 'image/jpeg' | 'image/jpg' | 'raw';

export interface PngConfig {
  /** 0 (stored) to 9 (smallest). Default 6. */
  compressionLevel?: number;
}

export interface JpegConfig {
  /** 0 to 1. Default 0.75. */
  quality?: number;
  /** Accepted only with the value `false`; progressive encoding is not supported. */
  progressive?: false;
  /** Accepted only with the value `true`; the encoder always subsamples chroma. */
  chromaSubsampling?: true;
}

/** Metadata of a PDF document. */
export interface PdfConfig {
  title?: string;
  author?: string;
  subject?: string;
  keywords?: string;
  creator?: string;
  creationDate?: Date;
  modDate?: Date;
}

export type EncodeConfig = PngConfig | JpegConfig;

export type FillRule = 'nonzero' | 'evenodd';
export type CanvasLineCap = 'butt' | 'round' | 'square';
export type CanvasLineJoin = 'round' | 'bevel' | 'miter';
export type GlobalCompositeOperation =
  | 'source-over' | 'source-in' | 'source-out' | 'source-atop'
  | 'destination-over' | 'destination-in' | 'destination-out' | 'destination-atop'
  | 'lighter' | 'copy' | 'xor'
  | 'multiply' | 'screen' | 'overlay' | 'darken' | 'lighten'
  | 'color-dodge' | 'color-burn' | 'hard-light' | 'soft-light'
  | 'difference' | 'exclusion' | 'hue' | 'saturation' | 'color' | 'luminosity';

export interface DOMMatrix2DInit {
  a?: number; b?: number; c?: number; d?: number; e?: number; f?: number;
  m11?: number; m12?: number; m21?: number; m22?: number; m41?: number; m42?: number;
}

export interface DOMPointInit { x?: number; y?: number; z?: number; w?: number }

export class DOMPoint {
  constructor(x?: number, y?: number, z?: number, w?: number);
  static fromPoint(point?: DOMPointInit): DOMPoint;
  x: number;
  y: number;
  z: number;
  w: number;
  toJSON(): { x: number; y: number; z: number; w: number };
}

/**
 * 2D matrix with the DOMMatrix interface. The members m13 to m44 exist and read as an identity;
 * setting them to anything else, or using a 3D operation, throws ERR_NOT_IMPLEMENTED.
 */
export class DOMMatrix {
  constructor(init?: string | number[] | Float32Array | Float64Array);
  static fromMatrix(other?: DOMMatrix2DInit): DOMMatrix;
  static fromFloat32Array(array: Float32Array): DOMMatrix;
  static fromFloat64Array(array: Float64Array): DOMMatrix;
  a: number; b: number; c: number; d: number; e: number; f: number;
  m11: number; m12: number; m13: number; m14: number;
  m21: number; m22: number; m23: number; m24: number;
  m31: number; m32: number; m33: number; m34: number;
  m41: number; m42: number; m43: number; m44: number;
  readonly is2D: true;
  readonly isIdentity: boolean;
  multiply(other?: DOMMatrix2DInit): DOMMatrix;
  multiplySelf(other?: DOMMatrix2DInit): DOMMatrix;
  preMultiplySelf(other?: DOMMatrix2DInit): DOMMatrix;
  translate(tx?: number, ty?: number, tz?: number): DOMMatrix;
  translateSelf(tx?: number, ty?: number, tz?: number): DOMMatrix;
  scale(sx?: number, sy?: number, sz?: number, ox?: number, oy?: number, oz?: number): DOMMatrix;
  scaleSelf(sx?: number, sy?: number, sz?: number, ox?: number, oy?: number, oz?: number): DOMMatrix;
  scaleNonUniform(sx?: number, sy?: number): DOMMatrix;
  scale3d(scale?: number, ox?: number, oy?: number, oz?: number): DOMMatrix;
  scale3dSelf(scale?: number, ox?: number, oy?: number, oz?: number): DOMMatrix;
  rotate(rotX?: number, rotY?: number, rotZ?: number): DOMMatrix;
  rotateSelf(rotX?: number, rotY?: number, rotZ?: number): DOMMatrix;
  rotateFromVector(x?: number, y?: number): DOMMatrix;
  rotateFromVectorSelf(x?: number, y?: number): DOMMatrix;
  rotateAxisAngle(x?: number, y?: number, z?: number, angle?: number): DOMMatrix;
  rotateAxisAngleSelf(x?: number, y?: number, z?: number, angle?: number): DOMMatrix;
  skewX(sx?: number): DOMMatrix;
  skewXSelf(sx?: number): DOMMatrix;
  skewY(sy?: number): DOMMatrix;
  skewYSelf(sy?: number): DOMMatrix;
  flipX(): DOMMatrix;
  flipY(): DOMMatrix;
  inverse(): DOMMatrix;
  invertSelf(): DOMMatrix;
  setMatrixValue(transformList: string): DOMMatrix;
  transformPoint(point?: DOMPointInit): DOMPoint;
  toFloat32Array(): Float32Array;
  toFloat64Array(): Float64Array;
  toString(): string;
  toJSON(): Record<string, number | boolean>;
}

/** A path that is independent of any canvas. Coordinates are user space; the transform in effect when it is drawn applies. */
export class Path2D {
  constructor(source?: Path2D | string);
  addPath(path: Path2D, transform?: DOMMatrix2DInit): void;
  closePath(): void;
  moveTo(x: number, y: number): void;
  lineTo(x: number, y: number): void;
  quadraticCurveTo(cpx: number, cpy: number, x: number, y: number): void;
  bezierCurveTo(cp1x: number, cp1y: number, cp2x: number, cp2y: number, x: number, y: number): void;
  arc(x: number, y: number, radius: number, startAngle: number, endAngle: number, counterclockwise?: boolean): void;
  arcTo(x1: number, y1: number, x2: number, y2: number, radius: number): void;
  ellipse(x: number, y: number, rx: number, ry: number, rotation: number, startAngle: number, endAngle: number, counterclockwise?: boolean): void;
  rect(x: number, y: number, w: number, h: number): void;
  roundRect(x: number, y: number, w: number, h: number, radii?: number | number[]): void;
}

export class CanvasPattern {
  /** The pattern keeps using the latest transform, also after it was assigned as a style. */
  setTransform(transform?: DOMMatrix2DInit): void;
}

export type PatternRepetition = 'repeat' | 'repeat-x' | 'repeat-y' | 'no-repeat' | '';

/** Non-premultiplied RGBA, 8 bits per channel. */
export class ImageData {
  constructor(width: number, height: number, settings?: ImageDataSettings);
  constructor(data: Uint8ClampedArray, width: number, height?: number, settings?: ImageDataSettings);
  readonly width: number;
  readonly height: number;
  readonly data: Uint8ClampedArray;
  readonly colorSpace: 'srgb';
  readonly pixelFormat: 'rgba-unorm8';
}

export interface ImageDataSettings {
  colorSpace?: 'srgb';
  pixelFormat?: 'rgba-unorm8';
}

export class CanvasGradient {
  /** @throws ERR_INDEX_SIZE if offset is outside 0..1, ERR_INVALID_COLOR if color cannot be parsed. */
  addColorStop(offset: number, color: string): void;
}

export type TextAlign = 'start' | 'end' | 'left' | 'right' | 'center';
export type TextBaseline = 'top' | 'hanging' | 'middle' | 'alphabetic' | 'ideographic' | 'bottom';

export class TextMetrics {
  readonly width: number;
  readonly actualBoundingBoxLeft: number;
  readonly actualBoundingBoxRight: number;
  readonly fontBoundingBoxAscent: number;
  readonly fontBoundingBoxDescent: number;
  readonly actualBoundingBoxAscent: number;
  readonly actualBoundingBoxDescent: number;
  readonly emHeightAscent: number;
  readonly emHeightDescent: number;
  readonly hangingBaseline: number;
  readonly alphabeticBaseline: number;
  readonly ideographicBaseline: number;
}

export type ImageSource = string | Buffer | Uint8Array | ArrayBuffer;

export class Image {
  constructor();
  /** Path, http(s) or file URL, data URI, or binary data. Assigning starts an asynchronous load. */
  src: ImageSource;
  onload: ((event: { type: 'load'; target: Image }) => void) | null;
  onerror: ((error: EaselkitError) => void) | null;
  /** True when no load is in progress. */
  readonly complete: boolean;
  readonly width: number;
  readonly height: number;
  readonly naturalWidth: number;
  readonly naturalHeight: number;
  addEventListener(type: 'load' | 'error', listener: (payload: any) => void): void;
  removeEventListener(type: 'load' | 'error', listener: (payload: any) => void): void;
  /** Resolves when the current source loaded, rejects if loading failed. */
  decode(): Promise<void>;
}

export interface LoadImageOptions {
  headers?: Record<string, string>;
  signal?: AbortSignal;
}

export function loadImage(source: ImageSource, options?: LoadImageOptions): Promise<Image>;

export interface FontFace {
  weight: number;
  style: 'normal' | 'italic' | 'oblique';
  /** 1 (ultra-condensed) to 9 (ultra-expanded). */
  width: number;
}

export const GlobalFonts: {
  /** Registers font data (TrueType, OpenType or collection). Returns the family names. */
  register(
    data: Buffer | Uint8Array | ArrayBuffer,
    family?: string,
    options?: { weight?: number | 'normal' | 'bold'; style?: 'normal' | 'italic' | 'oblique' },
  ): string[];
  registerFromPath(
    path: string,
    family?: string,
    options?: { weight?: number | 'normal' | 'bold'; style?: 'normal' | 'italic' | 'oblique' },
  ): string[];
  loadFontsFromDir(dir: string): number;
  loadSystemFonts(): number;
  has(family: string): boolean;
  readonly families: Array<{ family: string; styles: FontFace[] }>;
  clear(): void;
};

export function registerFont(
  path: string,
  properties: { family: string; weight?: number | 'normal' | 'bold'; style?: 'normal' | 'italic' | 'oblique' },
): void;
export function deregisterAllFonts(): void;

export class CanvasRenderingContext2D {
  readonly canvas: Canvas;

  font: string;
  textAlign: TextAlign;
  textBaseline: TextBaseline;
  direction: 'ltr' | 'rtl' | 'inherit';
  /** Only pixel values such as "2px" are accepted. */
  letterSpacing: string;
  wordSpacing: string;
  imageSmoothingEnabled: boolean;
  imageSmoothingQuality: 'low' | 'medium' | 'high';

  fillStyle: string | CanvasGradient | CanvasPattern;
  strokeStyle: string | CanvasGradient | CanvasPattern;
  shadowColor: string;
  shadowBlur: number;
  shadowOffsetX: number;
  shadowOffsetY: number;
  /** A CSS filter list. Supported: blur, brightness, contrast, drop-shadow, grayscale, hue-rotate, invert, opacity, saturate, sepia. */
  filter: string;
  lineWidth: number;
  lineCap: CanvasLineCap;
  lineJoin: CanvasLineJoin;
  miterLimit: number;
  lineDashOffset: number;
  globalAlpha: number;
  globalCompositeOperation: GlobalCompositeOperation;

  save(): void;
  restore(): void;
  reset(): void;
  isContextLost(): boolean;

  translate(x: number, y: number): void;
  scale(x: number, y: number): void;
  rotate(angle: number): void;
  transform(a: number, b: number, c: number, d: number, e: number, f: number): void;
  setTransform(a: number, b: number, c: number, d: number, e: number, f: number): void;
  setTransform(transform?: DOMMatrix2DInit): void;
  getTransform(): DOMMatrix;
  resetTransform(): void;

  beginPath(): void;
  closePath(): void;
  moveTo(x: number, y: number): void;
  lineTo(x: number, y: number): void;
  quadraticCurveTo(cpx: number, cpy: number, x: number, y: number): void;
  bezierCurveTo(cp1x: number, cp1y: number, cp2x: number, cp2y: number, x: number, y: number): void;
  arc(x: number, y: number, radius: number, startAngle: number, endAngle: number, counterclockwise?: boolean): void;
  arcTo(x1: number, y1: number, x2: number, y2: number, radius: number): void;
  ellipse(
    x: number, y: number, radiusX: number, radiusY: number, rotation: number,
    startAngle: number, endAngle: number, counterclockwise?: boolean,
  ): void;
  rect(x: number, y: number, w: number, h: number): void;
  /** Radii are plain numbers; DOMPointInit radii are not supported. */
  roundRect(x: number, y: number, w: number, h: number, radii?: number | number[]): void;

  fill(fillRule?: FillRule): void;
  fill(path: Path2D, fillRule?: FillRule): void;
  stroke(path?: Path2D): void;
  clip(fillRule?: FillRule): void;
  clip(path: Path2D, fillRule?: FillRule): void;
  isPointInPath(x: number, y: number, fillRule?: FillRule): boolean;
  isPointInPath(path: Path2D, x: number, y: number, fillRule?: FillRule): boolean;
  isPointInStroke(x: number, y: number): boolean;
  isPointInStroke(path: Path2D, x: number, y: number): boolean;

  fillRect(x: number, y: number, w: number, h: number): void;
  strokeRect(x: number, y: number, w: number, h: number): void;
  clearRect(x: number, y: number, w: number, h: number): void;

  fillText(text: string, x: number, y: number, maxWidth?: number): void;
  strokeText(text: string, x: number, y: number, maxWidth?: number): void;
  measureText(text: string): TextMetrics;

  drawImage(image: Image | Canvas, dx: number, dy: number): void;
  drawImage(image: Image | Canvas, dx: number, dy: number, dw: number, dh: number): void;
  drawImage(
    image: Image | Canvas,
    sx: number, sy: number, sw: number, sh: number,
    dx: number, dy: number, dw: number, dh: number,
  ): void;

  createLinearGradient(x0: number, y0: number, x1: number, y1: number): CanvasGradient;
  createRadialGradient(x0: number, y0: number, r0: number, x1: number, y1: number, r1: number): CanvasGradient;
  createConicGradient(startAngle: number, x: number, y: number): CanvasGradient;
  createPattern(image: Image | Canvas, repetition?: PatternRepetition | null): CanvasPattern;
  createImageData(width: number, height: number, settings?: ImageDataSettings): ImageData;
  createImageData(imageData: ImageData): ImageData;
  getImageData(sx: number, sy: number, sw: number, sh: number, settings?: ImageDataSettings): ImageData;
  putImageData(imageData: ImageData, dx: number, dy: number): void;
  putImageData(imageData: ImageData, dx: number, dy: number, dirtyX: number, dirtyY: number, dirtyWidth: number, dirtyHeight: number): void;

  setLineDash(segments: number[]): void;
  getLineDash(): number[];

  /** Starts a new page on a 'pdf' canvas. The size defaults to the canvas size. Throws on other canvas types. */
  addPage(width?: number, height?: number): void;
}

export class Canvas {
  constructor(width?: number, height?: number, type?: CanvasType);
  readonly type: CanvasType;
  /** Assigning a size clears the canvas and resets the context state. */
  width: number;
  height: number;
  readonly disposed: boolean;

  getContext(contextId: '2d', options?: object): CanvasRenderingContext2D;
  getContext(contextId: string, options?: object): null;

  /**
   * Encodes on the calling thread. On an 'svg' canvas this returns the SVG document and on a
   * 'pdf' canvas the PDF document; the mime type is optional there and must match the canvas.
   */
  toBuffer(mimeType?: BufferMimeType, config?: EncodeConfig): Buffer;
  toBuffer(mimeType: 'application/pdf', config?: PdfConfig): Buffer;
  toBuffer(mimeType: 'image/svg+xml'): Buffer;
  toBuffer(mimeType: undefined, config: PdfConfig): Buffer;
  /** Encodes on the thread pool and calls back. */
  toBuffer(
    callback: (err: Error | null, buffer: Buffer) => void,
    mimeType?: BufferMimeType,
    config?: EncodeConfig,
  ): void;

  /** Encodes on the thread pool. The pixels or recorded commands are copied when this is called. */
  encode(mimeType?: BufferMimeType, config?: EncodeConfig): Promise<Buffer>;
  encode(mimeType: 'application/pdf', config?: PdfConfig): Promise<Buffer>;
  encode(mimeType: 'image/svg+xml'): Promise<Buffer>;

  toDataURL(mimeType?: 'image/png' | 'image/jpeg' | string, quality?: number): string;
  toDataURL(
    mimeType: string | undefined,
    callback: (err: Error | null, url: string) => void,
  ): void;
  toDataURL(
    mimeType: string | undefined,
    quality: number | undefined,
    callback: (err: Error | null, url: string) => void,
  ): void;

  createPNGStream(config?: PngConfig): Readable;
  createJPEGStream(config?: JpegConfig): Readable;
  /** Only on 'pdf' canvases. The document is written on the thread pool and streamed in chunks. */
  createPDFStream(config?: PdfConfig): Readable;

  /** Frees the pixel memory. Any later use throws ERR_CANVAS_DISPOSED. */
  dispose(): void;
  [Symbol.dispose](): void;
}

export function createCanvas(width?: number, height?: number, type?: CanvasType): Canvas;

export const version: string;
/** Identifier of the platform binary in use, for example "win32-x64-msvc". */
export const platform: string | null;

declare const easelkit: {
  createCanvas: typeof createCanvas;
  Canvas: typeof Canvas;
  CanvasRenderingContext2D: typeof CanvasRenderingContext2D;
  CanvasGradient: typeof CanvasGradient;
  CanvasPattern: typeof CanvasPattern;
  DOMMatrix: typeof DOMMatrix;
  DOMPoint: typeof DOMPoint;
  ImageData: typeof ImageData;
  Path2D: typeof Path2D;
  TextMetrics: typeof TextMetrics;
  Image: typeof Image;
  loadImage: typeof loadImage;
  GlobalFonts: typeof GlobalFonts;
  registerFont: typeof registerFont;
  deregisterAllFonts: typeof deregisterAllFonts;
  version: string;
  platform: string | null;
};
export default easelkit;
