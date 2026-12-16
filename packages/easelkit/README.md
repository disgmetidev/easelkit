# easelkit

2D canvas for Node.js, backed by a Rust rasterizer, with an API compatible with node-canvas and the Web Canvas API.

```js
const fs = require('node:fs');
const { createCanvas, registerFont } = require('easelkit');

registerFont('Inter-Bold.ttf', { family: 'Inter', weight: 'bold' });

const canvas = createCanvas(400, 200);
const ctx = canvas.getContext('2d');

const sky = ctx.createLinearGradient(0, 0, 0, 200);
sky.addColorStop(0, '#1b2a49');
sky.addColorStop(1, '#e07a5f');
ctx.fillStyle = sky;
ctx.fillRect(0, 0, 400, 200);

ctx.fillStyle = '#f2cc8f';
ctx.beginPath();
ctx.arc(300, 70, 30, 0, Math.PI * 2);
ctx.fill();

ctx.fillStyle = 'white';
ctx.font = 'bold 28px Inter';
ctx.fillText('Hello', 20, 50);

fs.writeFileSync('out.png', canvas.toBuffer('image/png'));
```

Status: version 0.1.3 is published on npm. See [Limitations](#limitations) for what is missing and which platforms have a binary.

## Gallery

Everything below was drawn by easelkit itself: the cards come from `easelkit/discord` (see [Discord usage](#discord-usage)), and the animation is plain canvas calls. Click an image to open the code that draws it. The names, numbers and dates are sample values.

[![Animated level-up card](https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/discord-level-up.gif)](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/discord-level-up-gif.cjs)

[![Welcome card](https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/discord-welcome.png)](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/discord-welcome.cjs)

[![Server boost card](https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/discord-boost.png)](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/discord-boost.cjs)

[![Profile card](https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/discord-profile.png)](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/discord-profile.cjs)

## Install

```
npm install easelkit
```

The package ships prebuilt native binaries as optional dependencies (`@disgmetidev/easelkit-<platform>`). There is no `node-gyp` step, no install script and no system library requirement. Requires Node.js 18 or later. Binaries exist for Linux (x64 and arm64, glibc and musl) and Windows (x64 and arm64); there is none for macOS, where `require('easelkit')` throws `ERR_NATIVE_BINARY_NOT_FOUND`.

## API reference

All members listed here exist and are tested. Members of the Web Canvas API that are missing throw `ERR_NOT_IMPLEMENTED` instead of doing nothing; see Limitations.

### createCanvas(width?, height?, type?)

Returns a `Canvas`. Defaults are 300x150 and `'image'`. `type` is `'image'` (pixels), `'svg'` or `'pdf'` (recorded commands written as a document, see [SVG and PDF canvases](#svg-and-pdf-canvases)). Any other value throws `ERR_INVALID_ARGUMENT`.

Size limits: each side at most 32767, area at most 16384 x 16384 pixels. Zero is allowed (drawing is a no-op, encoding fails with `ERR_EMPTY_CANVAS`). Anything else throws `ERR_INVALID_SIZE`.

### Canvas

| Member | Notes |
| --- | --- |
| `width`, `height` | Assigning either clears the canvas and resets the context state. Negative, `NaN` or infinite values throw `ERR_INVALID_SIZE`; fractions are truncated. |
| `getContext('2d', options?)` | Returns the same context on every call. Other ids return `null`. Accepted options: `pixelFormat: 'RGBA32'`, `alpha: true`, `colorSpace: 'srgb'`, plus the hints `willReadFrequently` and `desynchronized`. Other values throw `ERR_UNSUPPORTED_OPTION`. |
| `toBuffer(mime?, config?)` | Synchronous. `mime` is `image/png` (default), `image/jpeg` or `raw`. On `svg` and `pdf` canvases it returns the document; `mime` is optional there and must be `image/svg+xml` or `application/pdf` to match. |
| `toBuffer(callback, mime?, config?)` | Encodes on the libuv thread pool and calls `callback(err, buffer)`. |
| `encode(mime?, config?)` | Same as the callback form, returns a `Promise<Buffer>`. The pixels are copied when `encode` is called, so later drawing does not affect the result. |
| `toDataURL(mime?, quality?)` | Synchronous. Also accepts a trailing callback. Unknown MIME types fall back to PNG, as in browsers. A zero-size canvas returns `'data:,'`. |
| `createPNGStream(config?)`, `createJPEGStream(config?)` | Readable streams. Encoding runs on the thread pool. |
| `createPDFStream(config?)` | Readable stream of a PDF document. Only on `pdf` canvases; other types throw `ERR_UNSUPPORTED_FORMAT`. |
| `dispose()` | Frees the pixel memory. Any later use of the canvas or its context throws `ERR_CANVAS_DISPOSED`. Calling it twice is allowed. `canvas[Symbol.dispose]()` is the same. |
| `disposed` | Boolean. |

Encoding options:

- PNG: `compressionLevel` 0 to 9 (default 6).
- JPEG: `quality` 0 to 1 (default 0.75, the node-canvas default). Alpha is composited over black. `progressive: false` and `chromaSubsampling: true` are accepted because they match what the encoder does; any other value throws.
- `raw`: premultiplied RGBA, 8 bits per channel, row-major.
- Any other option (`palette`, `filters`, `resolution`, ...) throws `ERR_UNSUPPORTED_OPTION`.

### CanvasRenderingContext2D

State: `save`, `restore`, `reset`, `isContextLost`.

Transforms: `translate`, `rotate`, `scale`, `transform`, `setTransform(a, b, c, d, e, f)`, `resetTransform`.

Paths: `beginPath`, `closePath`, `moveTo`, `lineTo`, `quadraticCurveTo`, `bezierCurveTo`, `arc`, `arcTo`, `ellipse`, `rect`, `roundRect(x, y, w, h, radii)` where `radii` is a number or an array of one to four numbers.

Drawing: `fill(fillRule?)`, `stroke()`, `clip(fillRule?)`, `fillRect`, `strokeRect`, `clearRect`. `fillRule` is `'nonzero'` or `'evenodd'`.

Style properties: `fillStyle`, `strokeStyle` (CSS color string or `CanvasGradient`), `lineWidth`, `lineCap`, `lineJoin`, `miterLimit`, `lineDashOffset`, `globalAlpha`, `globalCompositeOperation` (all 26 standard operators). Invalid values are ignored, as the specification requires; reading `fillStyle` returns the normalized color (`#rrggbb` or `rgba(r, g, b, a)`).

Dashes: `setLineDash`, `getLineDash`.

Path objects: `new Path2D()`, `new Path2D(path2d)` and `new Path2D('M0 0 L10 10 ...')` (SVG path data). Methods `moveTo`, `lineTo`, `quadraticCurveTo`, `bezierCurveTo`, `arc`, `arcTo`, `ellipse`, `rect`, `roundRect`, `closePath` and `addPath(path, matrix?)`. The context accepts them in `fill(path, rule?)`, `stroke(path)`, `clip(path, rule?)`, `isPointInPath(path, x, y, rule?)` and `isPointInStroke(path, x, y)`. Without a path argument these use the current path. Hit tests take the point in canvas pixels; the current transform does not move the point. Malformed SVG path data keeps the commands that were read before the error.

Transforms as objects: `getTransform()` returns a `DOMMatrix`; `setTransform` and `Path2D.addPath` also take a `DOMMatrix` or an object with `a` to `f` (or `m11` to `m42`).

Patterns: `createPattern(image, repetition)` with an `Image` or `Canvas` source and `repeat`, `repeat-x`, `repeat-y`, `no-repeat` (or empty, meaning `repeat`). The source is copied when the pattern is created. `pattern.setTransform(matrix)` applies at any time, also after the pattern was assigned to `fillStyle` or `strokeStyle`. The pattern lives in the coordinate space of the context transform at paint time.

Pixel access: `getImageData(sx, sy, sw, sh)`, `putImageData(imageData, dx, dy, dirtyX?, dirtyY?, dirtyWidth?, dirtyHeight?)`, `createImageData(width, height)` or `createImageData(imageData)`, and the `ImageData` class (`new ImageData(width, height)` or `new ImageData(uint8ClampedArray, width, height?)`). Pixels are non-premultiplied RGBA, 8 bits per channel, sRGB. `putImageData` replaces pixels and ignores the transform, clip, `globalAlpha`, shadows, filter and composite operator. Areas outside the canvas read as transparent black.

Shadows: `shadowColor`, `shadowBlur`, `shadowOffsetX`, `shadowOffsetY`. A shadow is drawn under fills, strokes, text and images when the color is not fully transparent and the blur or an offset is not zero. Offsets are in canvas pixels and do not follow the transform. The blur has a standard deviation of half of `shadowBlur`. `globalAlpha` and the alpha of gradients and images carry into the shadow. `clearRect` and `putImageData` cast no shadow.

Filters: `filter` takes a CSS filter list made of `blur(<px>)`, `brightness()`, `contrast()`, `grayscale()`, `sepia()`, `saturate()`, `hue-rotate()`, `invert()`, `opacity()` and `drop-shadow(<x> <y> <blur>? <color>?)`. Percentages and plain numbers are both accepted. `none` clears it. A string that does not parse is ignored, as in browsers; `url(...)` references throw `ERR_NOT_IMPLEMENTED`. The filter applies to each drawing call separately, before the shadow.

`DOMMatrix` and `DOMPoint` are exported. See Limitations for what `DOMMatrix` leaves out.

Gradients: `createLinearGradient`, `createRadialGradient`, `createConicGradient`. A gradient is a live object: color stops added after it was assigned still apply.

Text: `fillText(text, x, y, maxWidth?)`, `strokeText`, `measureText(text)` returning a `TextMetrics` with the twelve standard fields. Properties `font` (CSS shorthand), `textAlign`, `textBaseline`, `direction`, `letterSpacing` and `wordSpacing` (pixel values only, such as `'2px'`). Text is drawn as glyph outlines through the normal path pipeline, so gradients, transforms, clipping, `globalAlpha` and composite operators apply. Solid-color fills at a uniform scale use a glyph cache instead, with glyph positions rounded to a quarter pixel. See Fonts.

Images: `drawImage(image, dx, dy)`, `drawImage(image, dx, dy, dw, dh)` and `drawImage(image, sx, sy, sw, sh, dx, dy, dw, dh)`. The source is an `Image` or a `Canvas` (a canvas may be drawn onto itself). Negative destination sizes mirror. `imageSmoothingEnabled` and `imageSmoothingQuality` (`low`, `medium`, `high`) select nearest, bilinear or bicubic sampling; reductions below half size are pre-averaged. Non-finite arguments draw nothing.

Colors: hex (3, 4, 6, 8 digits), `rgb()`/`rgba()`, `hsl()`/`hsla()`, `hwb()`, the 148 named colors and `transparent`. Both comma and space/slash syntax are accepted.

### Image and loadImage

`loadImage(source, options?)` returns `Promise<Image>`. `source` is a file path, `file:` URL, `http(s)` URL (fetched with the global `fetch`; `options.headers` and `options.signal` are supported, default timeout 30 s, size limit 128 MiB), a `data:` URI, or a `Buffer`, `Uint8Array` or `ArrayBuffer`. Formats: PNG, JPEG, GIF (first frame only), WebP and SVG. Decoding runs on the thread pool.

An SVG is rasterized once, at the size its `width` and `height` give, so `drawImage` scales a bitmap and an enlarged SVG looks soft. Only `data:` URIs inside the document are followed; files and URLs it references are not loaded. Text uses the fonts you registered, not system fonts. Scripts and animation are ignored.

`new Image()` with `src`, `onload`, `onerror`, `addEventListener('load' | 'error')`, `removeEventListener`, `complete`, `width`, `height`, `naturalWidth`, `naturalHeight`, and `decode()` (a promise for the current load). Loading is always asynchronous, even for a `Buffer` or data URI. Assigning `src` again cancels the previous load. Drawing an image that has not loaded successfully throws `ERR_IMAGE_NOT_LOADED`.

### SVG and PDF canvases

`createCanvas(w, h, 'svg')` and `createCanvas(w, h, 'pdf')` return a canvas that records what is drawn and writes a vector document on output. Sizes are in pixels for SVG and points for PDF.

```js
const { createCanvas } = require('easelkit');

const pdf = createCanvas(595, 842, 'pdf');
const ctx = pdf.getContext('2d');
ctx.fillStyle = '#264653';
ctx.fillRect(40, 40, 200, 60);
ctx.addPage();
ctx.strokeRect(40, 40, 200, 60);

require('node:fs').writeFileSync('out.pdf', pdf.toBuffer('application/pdf', { title: 'Report' }));
```

- `toBuffer()`, `encode()`, `toDataURL()` and (PDF only) `createPDFStream()` write the document. Everything drawn up to that call is included; drawing afterwards does not change a buffer already taken.
- PDF options: `title`, `author`, `subject`, `keywords`, `creator` (strings) and `creationDate`, `modDate` (`Date`). SVG takes no options. Any other option throws `ERR_UNSUPPORTED_OPTION`.
- `ctx.addPage(width?, height?)` starts a new PDF page; the size defaults to the canvas size and the drawing state (transform, clip, styles) carries over. It throws `ERR_NOT_IMPLEMENTED` on other canvas types.
- Assigning `width` or `height` clears the recording, as it clears pixels on an image canvas.
- Text is written as glyph outlines, so no fonts are embedded and the text cannot be selected or searched. Registered fonts are needed, as for image canvases.
- Gradients, clipping, dashes, global alpha, transforms and images work. Images are embedded once per distinct content at their full resolution.

These throw `ERR_NOT_IMPLEMENTED` on `svg` and `pdf` canvases, because they cannot be written as vector output: shadows (non-zero `shadowBlur` or offsets), `filter` other than `none`, `globalCompositeOperation` other than `source-over`, pattern styles, conic gradients, `getImageData`, `putImageData`, drawing or patterning from an `svg` or `pdf` canvas, and `clearRect` unless it covers the whole page with no clip active. Encoding such a canvas as PNG, JPEG or raw throws `ERR_UNSUPPORTED_FORMAT`.

### CanvasGradient

`addColorStop(offset, color)`. Throws `ERR_INDEX_SIZE` for an offset outside 0..1 and `ERR_INVALID_COLOR` for an unparsable color.

### Errors

Errors thrown by easelkit have a string `code`:

`ERR_INVALID_SIZE`, `ERR_EMPTY_CANVAS`, `ERR_INVALID_COLOR`, `ERR_INVALID_ARGUMENT`, `ERR_INDEX_SIZE`, `ERR_UNSUPPORTED_FORMAT`, `ERR_UNSUPPORTED_OPTION`, `ERR_ENCODE`, `ERR_IMAGE_LOAD`, `ERR_IMAGE_DECODE`, `ERR_IMAGE_NOT_LOADED`, `ERR_FONT_LOAD`, `ERR_NO_FONTS`, `ERR_CANVAS_DISPOSED`, `ERR_NOT_IMPLEMENTED`, `ERR_NATIVE_BINARY_NOT_FOUND`.

Arguments that are not finite numbers make path, transform and rectangle methods do nothing, as the specification requires. They do not throw.

## Migrating from node-canvas

Change the import:

```diff
-const { createCanvas } = require('canvas');
+const { createCanvas } = require('easelkit');
```

What still works unchanged: `createCanvas`, `getContext('2d')`, the drawing API listed above, `toBuffer()` with or without callback, `toDataURL()`, `createPNGStream()`, `createJPEGStream()`, `loadImage()`, `Image`, `registerFont(path, { family, weight, style })`, `drawImage()`, `fillText()`, `strokeText()` and `measureText()`.

What differs today:

- `toBuffer('raw')` returns premultiplied RGBA. node-canvas returns native-endian ARGB32 (BGRA on little-endian machines).
- Everything in the "Not implemented" list below throws instead of working.
- `svg` and `pdf` canvases draw text as outlines and reject shadows, filters, patterns and non-default composite operations; node-canvas (Cairo) renders those. Output is not byte-identical to Cairo's.
- `getImageData`, `putImageData`, `createImageData`, `ImageData`, `Path2D`, `DOMMatrix`, `createPattern`, shadows and `filter` follow the Web API rather than node-canvas, where some of these differ or are missing. node-canvas' `ImageData` is non-premultiplied RGBA like the browser one.
- No fonts are available until you register one. Drawing or measuring text with no registered font throws `ERR_NO_FONTS`. node-canvas falls back to system fonts; call `GlobalFonts.loadSystemFonts()` to get that behavior.
- Bold and italic are never synthesized. `bold 20px Foo` only looks bold if a bold face of `Foo` is registered.
- `Image.src` accepts binary data directly; `onload` and `onerror` are always asynchronous.
- node-canvas specific context properties (`quality`, `textDrawingMode`, `patternQuality`, `antialias`) throw `ERR_NOT_IMPLEMENTED` when assigned.
- JPEG and PNG encoding options not listed above throw instead of being ignored.

easelkit-only additions: `encode()` (promise), `dispose()` and error codes.

## Discord usage

`easelkit/discord` is plain JavaScript on top of this API. It does not depend on discord.js; it only duck-types objects that have `displayAvatarURL()` or `avatarURL()`.

```js
const { AttachmentBuilder } = require('discord.js');
const { registerFont } = require('easelkit');
const { loadAvatar, rankCard, toAttachment } = require('easelkit/discord');

registerFont('Inter-Bold.ttf', { family: 'Inter', weight: 'bold' });

const card = await rankCard({
  username: member.displayName,
  avatar: await loadAvatar(member, { size: 256 }),
  level: 12,
  rank: 3,
  xp: 7340,
  requiredXp: 10000,
  fontFamily: 'Inter',
});
const file = await toAttachment(card, 'rank.png');
await interaction.reply({ files: [new AttachmentBuilder(file.attachment, { name: file.name })] });
```

Sample output, click an image to open its code. The names, numbers and dates are sample values.

[![Level up card](https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/discord-level-up.png)](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/discord-level-up.cjs)

[![Rank card](https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/discord-rank.png)](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/discord-rank.cjs)

The welcome, boost and profile cards are in the [Gallery](#gallery).

```js
const { welcomeCard, boostCard, levelUpCard } = require('easelkit/discord');

// guildMemberAdd
await welcomeCard({ username: member.displayName, avatar: member, serverName: guild.name, memberCount: guild.memberCount, fontFamily: 'Inter' });
// guildMemberUpdate, when premiumSince appears
await boostCard({ username: member.displayName, avatar: member, serverName: guild.name, boosts: guild.premiumSubscriptionCount, tier: guild.premiumTier, fontFamily: 'Inter' });
// your own level system
await levelUpCard({ username: member.displayName, avatar: member, level: 12, previousLevel: 11, reward: 'Maintainer role', fontFamily: 'Inter' });
```

| Function | Notes |
| --- | --- |
| `loadAvatar(source, { size?, extension?, fallback?, request? })` | Source is a path, URL, data URI, binary data, an `Image`, or an object with `displayAvatarURL()` / `avatarURL()`. If it fails and `fallback` is set, the fallback is loaded; otherwise the error is thrown. |
| `roundRect(ctx, x, y, w, h, radius?, { fill?, stroke?, lineWidth? })` | Builds the path; radii larger than half the short side are reduced. |
| `clipCircle(ctx, cx, cy, r)` | Starts a new path and clips to the circle. Use inside `save()` and `restore()`. |
| `drawAvatar(ctx, image, cx, cy, r, ring?)` | Draws the image cropped to a circle. |
| `wrapText(ctx, text, maxWidth, { maxLines?, ellipsis? })` | Returns lines for the current font. Splits words wider than the line; `maxLines` ends the last line with an ellipsis. |
| `fitText(ctx, text, maxWidth, { maxSize?, minSize?, font? })` | Sets the largest whole-pixel size that fits and returns `{ size, font, width, fits }`. |
| `progressBar(ctx, x, y, w, h, value, { background?, foreground?, radius?, border? })` | `value` is clamped to 0..1; `foreground` may be a list of colors. |
| `rankCard(options)`, `profileCard(options)` | Return a `Canvas` (934x282 and 760x480 by default). Fixed layouts with colors, size and background image options. `profileCard` takes up to four `{ label, value }` stats and up to four `roles` (`{ name, color }`). |
| `welcomeCard(options)`, `boostCard(options)`, `levelUpCard(options)` | Return a 1000x300 `Canvas`. `welcomeCard` takes `serverName` and `memberCount`; `boostCard` takes `serverName`, `boosts` and `tier`; `levelUpCard` takes `level`, `previousLevel` and `reward`. |
| `toAttachment(canvas, name?, { format?, quality? })` | Encodes on the thread pool and returns `{ attachment, name, contentType }` (PNG or JPEG). |

Every card draws the avatar blurred behind it (turn off with `backdrop: false`, or pass `backgroundImage`) and accepts `status` (`online`, `idle`, `dnd` or `offline`) to put a status dot on the avatar. Confetti and sparkles are placed from the username, so the same user always gets the same card.

Limits: the cards need a registered font; with none registered, text throws `ERR_NO_FONTS`. If `fontFamily` is not registered, the closest registered face is used. Cards have one fixed layout each; for anything else, build on the drawing helpers. Animated avatars load as their first frame.

## Browser usage

`easelkit-web` runs the same Rust renderer as WebAssembly, using the same JavaScript layer as the Node package. Drawing the same scene gives the same bytes as the native binary (the test suite compares seven scenes byte for byte).

```js
import { createCanvas, GlobalFonts } from 'easelkit-web';

const font = await (await fetch('/fonts/Inter-Bold.ttf')).arrayBuffer();
GlobalFonts.register(new Uint8Array(font), 'Inter');

const canvas = createCanvas(300, 120);
const ctx = canvas.getContext('2d');
ctx.font = '32px Inter';
ctx.fillText('hello', 20, 70);
document.querySelector('img').src = canvas.toDataURL();
```

The module starts the WebAssembly instance with a top-level `await`, so import it from an ES module. The `.wasm` file (4.4 MB, 1.6 MB with gzip -9) is loaded from the URL next to `index.js`. If your bundler moves assets, set `globalThis.EASELKIT_WASM` to the URL or the bytes before importing.

Differences from the Node package:

- No streams (`createPNGStream`, `createJPEGStream`, `createPDFStream` throw `ERR_NOT_IMPLEMENTED`).
- No file system: `registerFont(path)`, `GlobalFonts.registerFromPath`, `loadFontsFromDir`, `loadSystemFonts` and `loadImage(path)` do not work. Register fonts from bytes and load images from URLs, data URIs or bytes. System fonts are never used, so a font must be registered, as in Node.
- Encoding and decoding run on the calling thread, so large images block the page. The promises resolve, but work is not moved off the main thread.
- Binary results are `Buffer` objects from the `buffer` package (bundled), which are `Uint8Array` subclasses.
- `easelkit/discord` is not part of this package.
- The same renderer is a separate implementation from the browser's own canvas: pixels match easelkit on Node, not the browser's `<canvas>`.

## Supported platforms

The loader and the package layout cover these targets. Only Windows x64 has been built and tested. `.github/workflows/ci.yml` is written to build all six and test them, but it has not been run yet, so the other rows are unverified.

| Platform | Package | Status |
| --- | --- | --- |
| Windows x64 | `@disgmetidev/easelkit-win32-x64-msvc` | built and tested |
| Windows arm64 | `@disgmetidev/easelkit-win32-arm64-msvc` | not built; CI builds and tests it |
| Linux x64 glibc | `@disgmetidev/easelkit-linux-x64-gnu` | not built; CI builds and tests it |
| Linux x64 musl | `@disgmetidev/easelkit-linux-x64-musl` | not built; CI builds and tests it |
| Linux arm64 glibc | `@disgmetidev/easelkit-linux-arm64-gnu` | not built; CI builds and tests it |
| Linux arm64 musl | `@disgmetidev/easelkit-linux-arm64-musl` | not built; CI builds and tests it |

macOS, Android and FreeBSD are not targeted: there is no native binary for them, so `require('easelkit')` throws `ERR_NATIVE_BINARY_NOT_FOUND` on a Mac. Use the browser build (`easelkit-web`), or run the code on Linux or Windows, for example in a container, until macOS is added. The loader first tries a `.node` file next to the package, then the platform package. `EASELKIT_NATIVE_PATH` loads a binary from the given path instead, and loading fails if that file cannot be loaded. If you bundle your application, mark `easelkit` as external (`--external:easelkit` in esbuild), as with other native modules.

## Fonts

easelkit ships no font and reads no system font unless asked. Register what you need:

```js
const { registerFont, GlobalFonts } = require('easelkit');

registerFont('Inter-Bold.ttf', { family: 'Inter', weight: 'bold' });
GlobalFonts.registerFromPath('Inter-Regular.ttf', 'Inter');
GlobalFonts.register(buffer, 'From Memory');
GlobalFonts.loadFontsFromDir('./fonts');
GlobalFonts.loadSystemFonts();
```

`GlobalFonts` has `register`, `registerFromPath`, `loadFontsFromDir`, `loadSystemFonts`, `has(family)`, `families` and `clear()`. `deregisterAllFonts()` is `clear()`. The family, weight and style given at registration replace what the file declares; without them the file's own names are used. TrueType, OpenType and font collections are read; WOFF and WOFF2 are not.

Matching follows the CSS `font` shorthand: style, weight, size and a family list. The first family in the list that is registered wins; unregistered names are skipped. The generic names (`serif`, `sans-serif`, `monospace`, ...) resolve to the closest registered face (a monospaced one for `monospace`). Glyphs missing from the chosen face go through cosmic-text's fallback among the registered faces; if none has the glyph, the face's missing-glyph shape is drawn. Shaping, ligatures and right-to-left text are handled by cosmic-text. The font library is global to the process.

## Performance notes

Measured numbers are in [docs/benchmarks.md](https://github.com/disgmetidev/easelkit/blob/main/docs/benchmarks.md) (`node bench/run.cjs`). In short: drawing is slower than a Skia-based binding (about 2x to 3x for fills, 5x to 8x for text, shadows and scaled images), PNG encoding is faster. What is true by construction:

- `encode()` and the callback and stream forms encode on the thread pool; `toBuffer()` without callback blocks the calling thread.
- Drawing calls run on the calling thread. Each call crosses the Node-API boundary once.
- Pixel storage is 8-bit premultiplied RGBA, 4 bytes per pixel.
- Operators `source-in`, `source-out`, `destination-in`, `destination-atop` and `copy` allocate a temporary canvas-sized layer per draw call.
- `save()` copies the state; the clip mask is shared copy-on-write.
- With a shadow or a filter active, each drawing call renders into a temporary layer the size of the shape plus the blur reach, filters it and composites it. Large blurs cost time proportional to the layer area, not to the radius.
- Patterns that do not repeat in both directions allocate a canvas-sized clip mask per draw call.
- `svg` and `pdf` canvases keep every drawing command, with its path, until the canvas is resized, reset or disposed. Memory grows with the number of commands, and a copy of the command list is taken when a document is written.
- Loading an SVG that contains `<text>` copies the registered font data into the SVG engine once per load.

## Limitations

Not implemented (these throw `ERR_NOT_IMPLEMENTED` where the name exists on the context):

- Text: `fontKerning`, `fontStretch`, `fontVariantCaps`, `textRendering` (assigning throws).
- Output: WebP encoding. Only PNG, JPEG and raw can be encoded on image canvases.
- `roundRect` radii given as `DOMPointInit` objects.
- `ImageData` with other color spaces or pixel formats, and the `pixelFormat` choices of node-canvas contexts.
- SVG filters (`filter: url(#id)`).

Phase 3 limitations:

- `DOMMatrix` is two-dimensional. `m13` to `m44` read as an identity, and assigning anything else to them, passing a 16-value array that is not a plain 2D matrix, or calling a 3D operation (`translate` with z, `scale` with z, `rotate` around x or y, `rotateAxisAngle` around a non-z axis) throws `ERR_NOT_IMPLEMENTED`. `is2D` is always true. There is no `DOMMatrixReadOnly`.
- Shadow blur and `blur()` use the box-blur approximation of a Gaussian from the SVG specification (a true kernel below a standard deviation of 2), so edges differ slightly from browsers.
- With `source-in`, `source-out`, `destination-in`, `destination-atop` and `copy`, the shadow is composited only inside its own bounds, so those operators do not clear the rest of the canvas for the shadow layer. The shape itself behaves as before.
- Filter lengths are in canvas pixels and are not scaled by the transform. `drop-shadow()` without a color uses black, not the current color. Only `px` lengths and a bare `0` are accepted.
- Patterns are sampled directly with the selected smoothing; unlike `drawImage` there is no pre-averaging, so a pattern drawn far below its natural size can alias.
- Hit tests flatten curves into line segments and treat points exactly on an edge as undefined, either inside or outside.
- SVG path data in `new Path2D(string)` is read with svgtypes. Elliptical arcs become cubic curves with a tolerance of 0.1 user units, so a very large arc can deviate visibly from a true arc.
- Path coordinates beyond 10 million units are clamped before rasterizing, because the rasterizer fails on larger values.
- Reading pixels back after drawing semi-transparent content is lossy at low alpha, because pixels are stored premultiplied in 8 bits and converted on read.

Phase 4 limitations:

- SVG images are rasterized at load time at their natural size (rounded up to whole pixels). There is no re-rasterization at the drawn size, `loadImage` has no size option, and `.svgz` is not read. Documents larger than 32767 pixels per side or about 1 GiB decoded are rejected with `ERR_IMAGE_DECODE`.
- SVG rendering is resvg: static documents only. Fonts come from the registered set; a family that is not registered renders no text for that element.
- Vector canvases write what the context recorded, not what a rasterizer would produce: antialiasing and image resampling are up to the viewer. `imageSmoothingEnabled = false` is written as `image-rendering="optimizeSpeed"` in SVG and as an uninterpolated image in PDF; viewers may ignore it. `imageSmoothingQuality` is not recorded.
- `stroke()` under a non-invertible transform records nothing, as on image canvases.
- SVG radial gradients use `fx`, `fy` and `fr` for the start circle. When the two circles are not nested, browsers and the canvas cone extension can disagree. PDF radial shadings extend both ends like the canvas.
- PDF gradients with stop colors that have alpha are written with a luminosity soft mask, and colors and alpha are interpolated separately. Gradient stops that share the offset 1 keep only the first color.
- PDF output uses DeviceRGB, Flate compression, no font embedding, no tagged structure and no PDF/A. Dates are written in UTC.
- Vector canvases keep the same size limits as image canvases (32767 per side, 16384 x 16384 area).

Text and image limitations:

- Text is a single line. Newlines and tabs are drawn as spaces; there is no wrapping.
- No synthetic bold or oblique, no hinting, no `small-caps` (a `font` string containing it is rejected and ignored), no `font-variant` or `font-stretch` beyond what the shorthand's stretch keyword selects.
- Relative font sizes (`em`, `rem`, `%`) resolve against 16px, since there is no parent element. `pt`, `pc`, `in`, `cm`, `mm` and the size keywords follow browser conversions.
- Baselines other than `alphabetic` are computed from the font's ascent and descent, not read from the font's baseline tables, so they can differ from a browser by a pixel or more.
- Text metrics are computed from glyph outlines at the requested size. Subpixel positioning follows the outline, with no per-glyph pixel snapping.
- `letterSpacing` and `wordSpacing` accept pixel values only.
- `maxWidth` squeezes the text horizontally; it never changes the font size.
- Image encoding: PNG, JPEG, raw pixels, SVG and PDF. There is no GIF or animated output; an animation is a series of PNG frames joined with an external tool, as in [docs/examples/discord-level-up-gif.cjs](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/discord-level-up-gif.cjs).
- Image decoding: GIF yields the first frame only, EXIF orientation is not applied to JPEGs, embedded color profiles are not applied, animated WebP is not tested, and images larger than 32767 pixels per side or about 1 GiB decoded are rejected. `ImageBitmap` and video sources are not accepted by `drawImage`.
- Downscaling uses repeated 2x2 averaging followed by the selected filter. It is not identical to Chrome's mipmapping or Lanczos choices.
- `loadImage` over HTTP uses Node's `fetch`: redirects are followed, there is no cache and no retry.

Pixel formats: only RGBA8888 (`'RGBA32'`). RGB24, A8 and RGB565 are not supported and `getContext` rejects them. Contexts with `alpha: false` are not supported. Color space is sRGB only.

Rendering differences:

- Rasterization is tiny-skia, a port of a subset of Skia. Antialiasing coverage is close to Skia but not bit-identical to Chrome, Firefox, or the Cairo output of node-canvas. Expect single-level differences on edges and gradients. The tests compare against golden images produced by easelkit itself, not against a browser, so they detect regressions, not deviations from browsers.
- Anti-aliasing cannot be turned off.
- Radial gradients use tiny-skia's two-point conical implementation; edge cases with one circle containing the other and a large focal offset have not been compared with browsers.
- Gradient colors are interpolated in non-premultiplied space, as in Skia.
- PNG output is deflate-compressed by the `png` crate; byte output differs from libpng and from browsers. JPEG output differs from libjpeg. Decoded pixels are the comparison basis, not bytes.
- Canvas dimensions are capped at 32767 per side and 16384 x 16384 pixels of area.
- `toBuffer('raw')` is premultiplied RGBA, not node-canvas ARGB32.
- Unsupported features fail loudly. There is no silent fallback.

Platforms: only Windows x64 has been built. See the table above.

## Development

See [docs/development.md](https://github.com/disgmetidev/easelkit/blob/main/docs/development.md) for the layout, chosen dependency versions and commands.

```
npm install
npm run build       # release build of the native binary for this machine
npm test            # cargo tests, type check, node:test suite
```

## License

MIT. See [LICENSE](LICENSE).
