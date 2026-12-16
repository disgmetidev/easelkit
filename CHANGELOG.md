# Changelog

## easelkit 0.1.7

- Depends on the platform packages 0.1.4.

## Platform packages 0.1.4

- The entry point is a JavaScript file that checks the platform and loads the binary. The binary is the one in 0.1.2.

## easelkit 0.1.6

- Restored `EASELKIT_NATIVE_PATH`, removed in 0.1.5. A path that cannot be loaded is now an error instead of being skipped.
- On Linux the C library is detected from `/usr/bin/ldd` and the matching binary is tried first.
- The load error names the platform, architecture, C library and missing package.
- `index.mjs` imports the CommonJS build directly instead of using `createRequire`.
- Depends on the platform packages 0.1.3.

## Platform packages 0.1.3

- Added a README, a license file and complete package metadata. The binaries are the ones in 0.1.2.

## easelkit-web 0.1.4

- The bundle no longer embeds the Node package's `package.json`. The WebAssembly module is unchanged.

## easelkit 0.1.5

- One literal `require` per native binary. Removed `EASELKIT_NATIVE_PATH` and the use of `process.report`.
- Applications that are bundled must mark `easelkit` as external.
