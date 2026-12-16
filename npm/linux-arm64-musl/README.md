# @disgmetidev/easelkit-linux-arm64-musl

The native binary of [easelkit](https://www.npmjs.com/package/easelkit) for Linux arm64 with musl (Alpine). easelkit is a 2D canvas for Node.js with an API compatible with node-canvas and the Web Canvas API.

Do not install this package directly. It is an optional dependency of `easelkit`, and npm picks the one that matches the machine:

```sh
npm install easelkit
```

## Platform

| Field | Value |
|---|---|
| Rust target | `aarch64-unknown-linux-musl` |
| os | `linux` |
| cpu | `arm64` |
| libc | `musl` |
| Node.js | `>=18` |

The package holds one file, `easelkit.linux-arm64-musl.node`, a Node-API addon built from the Rust sources in [the repository](https://github.com/disgmetidev/easelkit). It has no JavaScript code, no dependencies and no install scripts.

## License

MIT, see [LICENSE](LICENSE).
