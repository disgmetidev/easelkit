'use strict';

// Entry point of the package. easelkit requires it by name and receives the native binding.
const TARGET = 'Linux x86_64 with musl';

if (process.platform !== 'linux' || process.arch !== 'x64') {
  throw new Error(
    `@disgmetidev/easelkit-linux-x64-musl is built for ${TARGET}, ` +
      `but this process is ${process.platform} ${process.arch}. Install easelkit instead of this package.`
  );
}

try {
  module.exports = require('./easelkit.linux-x64-musl.node');
} catch (err) {
  throw new Error(`cannot load the easelkit binary for ${TARGET}: ${err.message}`, { cause: err });
}
