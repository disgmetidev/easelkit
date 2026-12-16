# Development

## Layout

```
Cargo.toml                  workspace
crates/easelkit-core/       renderer in plain Rust, no napi or wasm
  src/canvas.rs             surface, state stack, drawing
  src/path.rs               path building, arcs, rounded rectangles
  src/style.rs              gradients and paint styles
  src/color.rs              CSS color parser and serializer
  src/matrix.rs             affine transform
  src/composite.rs          global composite operators
  src/encode.rs             PNG, JPEG, raw
  src/svg.rs                SVG image loading (usvg, resvg)
  src/vector.rs             command recording for svg and pdf canvases
  src/vector/to_svg.rs      SVG writer
  src/vector/to_pdf.rs      PDF writer (pdf-writer)
  tests/render.rs           pixel-level rendering tests
crates/easelkit-wasm/       wasm-bindgen binding with the same surface
crates/easelkit-node/       napi-rs binding (NativeCanvas, NativeContext, NativeGradient)
packages/easelkit/          npm package
  index.cjs, index.mjs      entry points
  index.d.ts                hand-written types
  lib/native.cjs            binary loader
  lib/canvas.cjs            Canvas, encoding options, streams
  lib/context.cjs           CanvasRenderingContext2D
npm/                        per-platform package manifests (generated)
test/                       node:test suites, helpers, reference images
docs/                       this file and examples
```

`bench` is created in phase 7. The Discord helpers live in `packages/easelkit/discord` and ship inside the easelkit package.

## Design notes

- The canvas and its contexts share one `Mutex<Option<Canvas>>`. `dispose()` empties the option, so every later call fails with `ERR_CANVAS_DISPOSED`. Async encoding works on a copy of the pixels and is not affected by dispose or later drawing.
- Path points are stored after multiplication by the matrix that was current when they were added. Filling uses an identity transform. Stroking maps the path back through the inverse matrix and lets tiny-skia stroke in user space, so the line width is transformed by the matrix at stroke time. A singular matrix draws nothing.
- Gradient and style coordinates are in the user space at paint time.
- Operators that change pixels outside the drawn shape (`source-in`, `source-out`, `destination-in`, `destination-atop`, `copy`) draw the shape into a transparent layer and composite the whole layer, because tiny-skia only blends inside shape coverage.
- JPEG encoding needs no alpha division: premultiplied RGB equals color composited over black.
- Style objects assigned to `fillStyle` are tracked in JS (so identity is preserved on read-back) and saved/restored with a JS-side stack that mirrors the native one.
- Images are decoded to premultiplied RGBA `Bitmap`s held in an `Arc`, and drawn with a tiny-skia `Pattern` shader. The source rectangle is clamped to the image and the destination rectangle shrinks in proportion. A fractional source rectangle is cropped to an integer pixmap first. While the device scale is below 0.5 the bitmap is halved with a 2x2 box filter, which stands in for mipmaps.
- Drawing a canvas as an image copies its pixels first and releases the source lock, then locks the destination, so a canvas can draw onto itself without deadlock.
- The font library is a global `Mutex` around a cosmic-text `FontSystem` built from an empty fontdb, so system fonts are never loaded implicitly. Glyph outlines come from swash at the font's units-per-em, are cached per face and glyph, and are filled or stroked through the same device-space path code as any other shape.
- The CSS `font` shorthand is parsed in `fontspec.rs`; cosmic-text only sees the resolved family, weight, style and size.
- `Image` loads asynchronously by design: `src` starts a token-guarded async load, and a newer assignment discards the result of an older one.
- Every drawing call ends in `Canvas::paint` or `Canvas::render` (`canvas/effects.rs`). With no shadow, filter or area-changing operator it draws straight onto the pixmap. Otherwise it draws into a layer covering the shape bounds plus the filter and shadow reach, runs the filter chain on the layer, builds the shadow from the filtered layer's alpha, then composites shadow and layer with the current operator and clip.
- Blur is `blur.rs`: a true kernel below sigma 2, three box passes otherwise, linear in pixel count. Filters are `filter.rs`; color filters work on unpremultiplied values.
- Patterns always use tiny-skia's two-axis repeat. `repeat-x`, `repeat-y` and `no-repeat` cut the result with a device-space path added to the clip mask, built from the pattern transform and the context transform.
- Path2D objects are the same `Path` type as the current path, built with an identity matrix. Drawing one transforms it by the current matrix and reuses the device-space code path. Hit testing runs on flattened curves with an even-odd or winding count.
- Stroke hit testing builds the stroke outline with tiny-skia in user space, so the line width follows the transform.
- `Path::to_skia` clamps coordinates to plus or minus 1e7, because tiny-skia's scan converter asserts on fixed-point overflow with values near 1e9.
- `DOMMatrix` is implemented in JavaScript only; the native side takes six numbers.
- A vector canvas (`Canvas::new_vector`) has no pixmap. Every fill, stroke, clip and image draw is routed to `canvas/vector_draw.rs`, which appends an `Op` to a `Recorder`. Fills keep the device-space path; strokes keep the user-space path and the matrix, so line width and dashes scale as they do when rasterizing. Clips are a linked chain of device-space paths (`ClipNode`) instead of a mask. Text reuses the glyph outline path, so it needs no font embedding.
- `Document` is an immutable copy of the recording (ops are `Arc`s, so copying is cheap). The napi layer takes it under the canvas lock and writes it on the thread pool, which makes output independent of later drawing and of dispose.
- The SVG writer groups consecutive operations that share a clip chain into nested `<g clip-path>` elements and shares gradients and images through `<defs>`. Images are PNG data URIs referenced with `<use>`. resvg 0.51 ignores `image-rendering="pixelated"`, so disabled smoothing is written as `optimizeSpeed`, which resvg and browsers both honor.
- The PDF writer draws in device space under a flip matrix, writes gradients as shading patterns with stitched exponential functions, and writes translucent gradient stops as a luminosity soft mask whose form is drawn in device space (the `gs` operator runs before any `cm`, so the mask space equals device space). Pattern matrices map to default page space, so they include the page flip. Images are Flate-compressed RGB with a separate alpha image used as `SMask`.
- SVG images are rasterized by resvg when `Bitmap::decode` sees an `<svg` start. The `image_href` string resolver is replaced with one that returns nothing, so only `data:` URIs are followed and a document cannot read local files. usvg 0.51 uses fontdb 0.24 while cosmic-text uses 0.23, so registered faces are copied into a usvg database (`Library::export_faces`) only for documents that contain `<text`.
- Errors from synchronous native calls carry their code through napi's error status. Errors from the async encode task use a `[ERR_CODE] message` prefix that `lib/errors.cjs` converts.

## Dependency versions

Checked on 2026-12-15 against crates.io and npm.

| Dependency | Version | Why |
| --- | --- | --- |
| Rust toolchain | 1.96.0 | Installed stable. napi 3.17 needs 1.88 or later. |
| tiny-skia | 0.12.0 | Latest release. Provides all blend modes, linear, radial and sweep gradients, masks and dashing. Built with `std` and `simd`, without its PNG feature. |
| png | 0.18.1 | Latest release. Used directly so PNG output is unpremultiplied RGBA with a compression setting. |
| jpeg-encoder | 0.7.1 | Latest release. Pure Rust, no C build step. |
| thiserror | 2.0.21 | Latest release. |
| napi | 3.17.0 | Latest release, feature `napi8`. Node-API 8 is available from Node 18. |
| napi-derive | 3.8.0 | Latest release. |
| napi-build | 2.7.0 | Latest release. |
| @napi-rs/cli | 3.12.0 | Latest release. Builds the binary and creates platform package manifests. |
| typescript | 7.0.2 | Latest release, used only to check `index.d.ts`. |
| @types/node | 24.19.5 | Matches the Node 24 used for development. |

| cosmic-text | 0.19.0 | Latest release. `std` and `swash` features only, so no system font discovery and no rendering backend beyond outlines. |
| swash | 0.2.11 | Latest release. Glyph outline extraction. |
| image | 0.25.10 | Latest release. Only the png, jpeg, gif and webp decoders are enabled. |
| svgtypes | 0.16.2 | Latest release. Parses SVG path data for `Path2D(string)`; the simplifying parser turns arcs, relative and smooth commands into absolute lines and curves. |
| fontdb | 0.23 | Pulled in by cosmic-text and used through its re-export for matching and registration. |
| resvg, usvg | 0.51.0 | Latest release. Default features off; only `fontdb` (text with registered fonts) and `raster-images` (embedded PNG, JPEG, GIF, WebP). No system fonts, no SVGZ. They use tiny-skia 0.12, the same version as the core, and fontdb 0.24. |
| pdf-writer | 0.16.0 | Latest release. Low-level PDF object writer from the Typst project; the document structure is built in `vector/to_pdf.rs`. |
| miniz_oxide | 0.9.1 | Latest release. Flate compression for PDF streams. |
| lopdf | 0.48.0 | Latest release, dev-dependency without default features. Only the tests use it, to parse the PDF that is written and check its structure. |

| wasm-bindgen, wasm-bindgen-cli | 0.2.130 | Latest release. The crate and the CLI must be the same version, so the crate is pinned with `=`. Install the CLI with `cargo install wasm-bindgen-cli --version 0.2.130 --locked`. |
| js-sys, wasm-bindgen-futures | 0.3.107, 0.4.80 | Resolved by Cargo from the wasm-bindgen release. |
| esbuild | 0.28.2 | Latest release. Bundles the JavaScript layer for the browser. |
| buffer | 6.0.3 | Latest release. `Buffer` for the browser bundle, because the JS layer returns and consumes Buffers. |

## Browser build

`crates/easelkit-wasm` mirrors the napi binding (same classes, same method names and argument order) with wasm-bindgen. When a method is added to `easelkit-node`, add it there too; the byte-for-byte test in `test/web.test.mjs` only covers what its scenes use. Differences: no thread pool, so the async methods are `async fn` running inline; no file system, so no directory or system font loading; errors are `Error` objects with a `code` property (async ones keep the `[ERR_CODE] message` prefix).

`packages/easelkit-web/scripts/build.mjs` builds the wasm module with the `wasm` cargo profile (release, `opt-level = "s"`, debug info stripped but not symbols, which wasm-bindgen needs), runs wasm-bindgen with `--target web`, and bundles `packages/easelkit/index.cjs` with esbuild. In the bundle `lib/native.cjs` becomes `src/native.js` (the wasm classes, with byte results wrapped as Buffer), and `node:fs`, `node:url`, `node:stream` become stubs in `src/stubs` that fail with a clear error. `src/boot.js` is imported first so the wasm instance exists before the JS layer reads the binding. `index.d.ts` is derived from the Node types.

wasm-opt is not used (not installed). Running it on `dist/easelkit_wasm_bg.wasm` would shrink the file further.

Build and test: `npm run build:web` then `node --test test/web.test.mjs`. The test skips itself when `dist` is missing.

## Commands

```
npm run build          native binary, release, current platform
npm run build:debug    same, debug profile
npm run test:rust      cargo test -p easelkit-core
npm run test:types     type check of test/types/usage.ts against index.d.ts
npm run test:js        node:test suites in test/
npm run npm-dirs       regenerate npm/<platform>/package.json from packages/easelkit/package.json
UPDATE_FIXTURES=1 node test/run.cjs    rewrite reference images
```

The build writes `packages/easelkit/easelkit.<platform>.node`. The loader picks it up from there.

## Reference images

`test/fixtures/ref/*.png` were rendered by easelkit and checked by eye. They are regression references, not browser output. A failing comparison writes `test/output/<name>.actual.png` and `<name>.diff.png`. Tolerance is per channel; the helper is `test/helpers/compare.cjs`.

Rewrite them only after confirming a rendering change is intended, then look at the new images.

## CI

`.github/workflows/ci.yml` runs on pushes to `main` and on pull requests. It has not been run yet; expect to fix things on the first runs. Jobs:

- `rust`: clippy with warnings as errors, and `cargo test --workspace`.
- `build`: the six native targets from `napi.targets`, each uploaded as an artifact named `binding-<target>`. Linux glibc uses `--use-napi-cross`, musl uses zig with `-x`, and Windows builds on its own runner (arm64 is a cross build on the x64 runner).
- `test`: runs `node test/run.cjs` against the built binary on Linux x64 and arm64 (glibc), Windows x64 and Windows arm64. `test-musl` runs the same inside `node:24-alpine` for x64 and arm64. `test-node-versions` runs Node 18, 20 and 22 on Linux x64.
- `types`: `npm run test:types`.
- `web`: builds the wasm package and runs the byte-for-byte comparison with the native binary.

Not covered: macOS has no binary. It was dropped because the package targets Linux servers (Discord bots) and browsers, and hosted macOS runners were unavailable; to add it back, restore `x86_64-apple-darwin` and `aarch64-apple-darwin` in `napi.targets`, run `npm run npm-dirs`, add the `darwin` entries to `BINARIES` in `lib/native.cjs` and add macOS build and test jobs. The browser build is not run in a browser in CI.

## Publishing (not done by this repository's scripts)

Nothing here runs `npm publish` or `cargo publish`. Checklist before the first release:

1. Names: `easelkit`, `easelkit-web`, `@disgmetidev/easelkit`, `@disgmetidev/easelkit-web` and the platform packages returned 404 from the npm registry on 2026-12-15, so they looked unused. npm can still refuse a name that is too close to an existing one when you publish; if it refuses `easelkit`, rename the main package to `@disgmetidev/easelkit` (and the web one likewise).
2. Done: the repository is https://github.com/disgmetidev/easelkit and `repository` is filled in.
3. Done on 2026-12-15: CI run 49661309060 built and tested the six targets, Node 18, 20 and 22, the types and the browser bundle, all green. Re-check that the latest run on `main` is green before publishing. The reference images were produced on Windows and also passed on Linux and arm64.
4. Download the `binding-*` artifacts into `packages/easelkit/artifacts/<target>/`, then `npx napi artifacts --package-json-path packages/easelkit/package.json --output-dir packages/easelkit/artifacts --npm-dir npm` copies each binary into `npm/<platform>/`.
5. `napi prepublish -t npm` adds `optionalDependencies` to `packages/easelkit/package.json`.
6. Run `npm run build:web` and the manual browser check above.
7. `npm pack --dry-run` in each package. `packages/easelkit` must contain `lib/` and `discord/`; `packages/easelkit-web` must contain `dist/` and `index.d.ts`.
8. Publish each `npm/<platform>` package, then `packages/easelkit`, then `packages/easelkit-web`.
9. The Rust crates are not published (`publish = false`). See [CHANGELOG.md](../CHANGELOG.md) for package versions.

The `package.json`, README and license in each `npm/<platform>` directory are edited by hand. `npm run npm-dirs` overwrites the first two; review the diff if you run it.

A new platform package version has to be published before `package-lock.json` can point to it: publish the platform packages, run `npm install --package-lock-only`, commit, and only then push. `npm ci` fails in CI otherwise.
