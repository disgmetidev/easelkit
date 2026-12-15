# Benchmarks

Run `node bench/run.cjs`. Add `--compare` to also time `canvas` or `@napi-rs/canvas` when they are installed; neither is a dependency of this repository. Each case runs once to warm up, then for at least five runs or 1.5 seconds, and the median is reported. Every run ends by reading one pixel with `getImageData`, because some libraries record drawing commands and rasterize later.

One run on one machine (Windows 11, Node 24.14.1, x64, release build, DejaVu Sans). Median milliseconds per run, lower is better. Measured after the 0.1.2 text and shadow changes:

| Case | easelkit | @napi-rs/canvas |
| --- | --- | --- |
| fillRect x 1000 (800x600) | 10.0 | 3.3 |
| stroked paths x 500 | 67.6 | 20.0 |
| linear gradient fill (1920x1080) | 11.1 | 6.6 |
| fillText x 200 | 11.5 | 2.4 |
| drawImage scaled x 200 | 71.5 | 9.4 |
| shadowBlur 12, 50 shapes | 7.2 | 1.3 |
| PNG encode (1920x1080 gradient) | 104.4 | 425.2 |
| JPEG encode (1920x1080 gradient) | 26.5 | 26.7 |

What this says:

- Drawing in easelkit is slower than a Skia-based binding: about 2x to 3x for fills and strokes, about 5x for text, 6x for shadows and 8x for scaled images. Before 0.1.2 text was about 29x and shadows about 10x slower in this run. The remaining gap is mostly in the rasterizer and in the blur, which runs one pixel at a time.
- Text fills with a solid color and a uniform scale take a glyph cache path: each glyph is rasterized once per size and quarter-pixel offset and the cached coverage is composited. This changes antialiasing slightly compared with filling the outlines (largest channel difference 58 on the reference text scene); other cases still fill outlines. Shadows copy and blend the layer directly when the operator is source-over and no clip is active.
- PNG encoding is faster in easelkit for this image, JPEG encoding is the same.
- `@napi-rs/canvas` may skip work that easelkit does (it was not checked whether a one-pixel read forces every pending command), so treat the drawing rows as an upper bound on the gap rather than an exact figure.
- Scaled `drawImage` was not tuned yet.
- Absolute numbers differ between runs by 10% or so (the PNG and JPEG rows moved the other way between two runs), so only large differences mean anything.

Not measured: the browser build, `svg` and `pdf` canvases, memory use, other platforms.
