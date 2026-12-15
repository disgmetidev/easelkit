# Benchmarks

Run `node bench/run.cjs`. Add `--compare` to also time `canvas` or `@napi-rs/canvas` when they are installed; neither is a dependency of this repository. Each case runs once to warm up, then for at least five runs or 1.5 seconds, and the median is reported. Every run ends by reading one pixel with `getImageData`, because some libraries record drawing commands and rasterize later.

One run on one machine (Windows 11, Node 24.14.1, x64, release build, DejaVu Sans). Median milliseconds per run, lower is better:

| Case | easelkit | @napi-rs/canvas |
| --- | --- | --- |
| fillRect x 1000 (800x600) | 9.3 | 3.2 |
| stroked paths x 500 | 63.9 | 18.7 |
| linear gradient fill (1920x1080) | 10.8 | 6.0 |
| fillText x 200 | 55.1 | 1.9 |
| drawImage scaled x 200 | 52.2 | 6.1 |
| shadowBlur 12, 50 shapes | 10.1 | 1.0 |
| PNG encode (1920x1080 gradient) | 81.6 | 399.8 |
| JPEG encode (1920x1080 gradient) | 21.5 | 21.2 |

What this says:

- Drawing in easelkit is slower than a Skia-based binding, by about 2x for simple fills and about 10x to 30x for text, scaled images and shadows. These are the weak spots; text goes through glyph outlines and a path fill for every glyph, and shadows render into a temporary layer.
- PNG encoding is faster in easelkit for this image, JPEG encoding is the same.
- `@napi-rs/canvas` may skip work that easelkit does (it was not checked whether a one-pixel read forces every pending command), so treat the drawing rows as an upper bound on the gap rather than an exact figure.
- Nothing was tuned for these cases yet.

Not measured: the browser build, `svg` and `pdf` canvases, memory use, other platforms.
