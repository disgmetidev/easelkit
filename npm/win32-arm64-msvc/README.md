# @disgmetidev/easelkit-win32-arm64-msvc

The native binary of [easelkit](https://www.npmjs.com/package/easelkit) for Windows arm64. easelkit is a 2D canvas for Node.js with an API compatible with node-canvas and the Web Canvas API.

Do not install this package directly. It is an optional dependency of `easelkit`, and npm picks the one that matches the machine:

```sh
npm install easelkit
```

## Platform

| Field | Value |
|---|---|
| Rust target | `aarch64-pc-windows-msvc` |
| os | `win32` |
| cpu | `arm64` |
| Node.js | `>=18` |

The package holds one file, `easelkit.win32-arm64-msvc.node`, a Node-API addon built from the Rust sources in [the repository](https://github.com/disgmetidev/easelkit). It has no JavaScript code, no dependencies and no install scripts.

## License

MIT, see [LICENSE](LICENSE).
