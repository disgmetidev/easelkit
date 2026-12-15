import init from '../wasm/easelkit_wasm.js';

// Pass the module location or its bytes through globalThis.EASELKIT_WASM when the default
// (the .wasm file next to this script) is not reachable, for example in a bundler that moves assets.
await init({ module_or_path: globalThis.EASELKIT_WASM ?? new URL('./easelkit_wasm_bg.wasm', import.meta.url) });
