import type { Canvas, CanvasGradient, CanvasPattern, CanvasRenderingContext2D, Image } from '../index';

/** Anything loadAvatar accepts: a path, URL, data URI, binary data, an Image, or a discord.js User or GuildMember. */
export type AvatarSource =
  | string
  | Buffer
  | Uint8Array
  | ArrayBuffer
  | Image
  | { displayAvatarURL(options?: object): string }
  | { avatarURL(options?: object): string | null };

export interface LoadAvatarOptions {
  /** Requested CDN size for objects with displayAvatarURL(). Default 128. */
  size?: number;
  /** Default 'png'. */
  extension?: string;
  /** Used when the first source fails to load. */
  fallback?: AvatarSource;
  /** Options passed to loadImage for URL sources. */
  request?: { headers?: Record<string, string>; signal?: AbortSignal };
}

export function loadAvatar(source: AvatarSource, options?: LoadAvatarOptions): Promise<Image>;

export interface RoundRectPaint {
  fill?: string | CanvasGradient | CanvasPattern;
  stroke?: string | CanvasGradient | CanvasPattern;
  lineWidth?: number;
}

/** Radii larger than half the shorter side are reduced. */
export function roundRect(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  width: number,
  height: number,
  radius?: number | number[],
  paint?: RoundRectPaint,
): void;

export function clipCircle(ctx: CanvasRenderingContext2D, cx: number, cy: number, radius: number): void;

export function drawAvatar(
  ctx: CanvasRenderingContext2D,
  image: Image,
  cx: number,
  cy: number,
  radius: number,
  ring?: { color: string; width: number },
): void;

export interface WrapTextOptions {
  maxLines?: number;
  /** Default U+2026. */
  ellipsis?: string;
}

export function wrapText(ctx: CanvasRenderingContext2D, text: string, maxWidth: number, options?: WrapTextOptions): string[];

export interface FitTextOptions {
  /** Default 48. */
  maxSize?: number;
  /** Default 10. */
  minSize?: number;
  /** CSS font whose pixel size is replaced. Defaults to ctx.font. */
  font?: string;
}

export interface FitTextResult {
  size: number;
  font: string;
  width: number;
  fits: boolean;
}

export function fitText(ctx: CanvasRenderingContext2D, text: string, maxWidth: number, options?: FitTextOptions): FitTextResult;

export interface ProgressBarOptions {
  background?: string;
  /** One color, or a list that becomes an even gradient. */
  foreground?: string | string[];
  radius?: number;
  border?: { color: string; width: number };
}

export function progressBar(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  width: number,
  height: number,
  value: number,
  options?: ProgressBarOptions,
): void;

export interface CardOptions {
  username: string;
  avatar?: AvatarSource;
  /** Family registered with registerFont or GlobalFonts. Default 'sans-serif', which needs a registered font of that name. */
  fontFamily?: string;
  width?: number;
  height?: number;
  background?: string;
  backgroundImage?: AvatarSource;
  backgroundOpacity?: number;
  accent?: string;
  textColor?: string;
}

export interface RankCardOptions extends CardOptions {
  level: number;
  xp: number;
  requiredXp: number;
  rank?: number;
  barColors?: string[];
}

export interface ProfileCardOptions extends CardOptions {
  tag?: string;
  bio?: string;
  stats?: { label: string; value: string | number }[];
}

export function rankCard(options: RankCardOptions): Promise<Canvas>;
export function profileCard(options: ProfileCardOptions): Promise<Canvas>;

export interface Attachment {
  attachment: Buffer;
  name: string;
  contentType: string;
}

export interface AttachmentOptions {
  format?: 'png' | 'jpeg' | 'jpg';
  /** 0 to 1, JPEG only. */
  quality?: number;
}

export function toAttachment(canvas: Canvas, name?: string, options?: AttachmentOptions): Promise<Attachment>;
