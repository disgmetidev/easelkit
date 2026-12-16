# easelkit-web

easelkit compiled to WebAssembly for the browser: the same Rust renderer and the same JavaScript API as the `easelkit` package for Node.js, which is API-compatible with node-canvas and the Web Canvas API.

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

## Gallery

Every image below was rendered by the WebAssembly build of this package. Click an image to open the code that draws it; the helpers they share are in [common.mjs](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/web/common.mjs). All names and numbers are sample values.

[![Animated article header with a typed headline](https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/web-article-header.gif)](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/web/article-header.mjs)

### Game stats

[![Game server status with players online, TPS, ping, uptime and staff](https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/web-server-stats.png)](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/web/server-stats.mjs)

[![VALORANT competitive profile with agents, weapons and recent matches](https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/web-valorant-stats.png)](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/web/valorant-stats.mjs)

[![Season summary with score per match and results](https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/web-season-summary.png)](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/web/season-summary.mjs)

VALORANT and the names of its agents, maps and weapons are trademarks of Riot Games. This example only uses them as text and is not affiliated with or endorsed by Riot Games.

### Community

[![Community activity with most active members and messages per day](https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/web-community-widget.png)](https://github.com/disgmetidev/easelkit/blob/main/docs/examples/web/community-widget.mjs)

<a href="https://github.com/disgmetidev/easelkit/blob/main/docs/examples/web/collectible-card.mjs"><img alt="Collectible card" src="https://raw.githubusercontent.com/disgmetidev/easelkit/main/docs/images/web-collectible-card.png" width="400"></a>

## Loading

The module starts the WebAssembly instance with a top-level `await`, so import it from an ES module. The `.wasm` file (4.4 MB, 1.6 MB with gzip -9) is loaded from the URL next to `index.js`. If your bundler moves assets, set `globalThis.EASELKIT_WASM` to the URL or the bytes before importing.

Differences from the Node package:

- No streams (`createPNGStream`, `createJPEGStream`, `createPDFStream` throw `ERR_NOT_IMPLEMENTED`).
- No file system: `registerFont(path)`, `GlobalFonts.registerFromPath`, `loadFontsFromDir`, `loadSystemFonts` and `loadImage(path)` do not work. Register fonts from bytes and load images from URLs, data URIs or bytes. System fonts are never used, so a font must be registered, as in Node.
- Encoding and decoding run on the calling thread, so large images block the page. The promises resolve, but work is not moved off the main thread.
- Binary results are `Buffer` objects from the `buffer` package (bundled), which are `Uint8Array` subclasses.
- `easelkit/discord` is not part of this package.
- The same renderer is a separate implementation from the browser's own canvas: pixels match easelkit on Node, not the browser's `<canvas>`.

The full API reference, limitations and the Discord helpers (Node only) are in the [easelkit README](https://github.com/disgmetidev/easelkit/blob/main/README.md).
