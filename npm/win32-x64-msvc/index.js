'use strict';

// Entry point of the package. easelkit requires it by name and receives the native binding.
const TARGET = 'Windows x64';

if (process.platform !== 'win32' || process.arch !== 'x64') {
  throw new Error(
    `@disgmetidev/easelkit-win32-x64-msvc is built for ${TARGET}, ` +
      `but this process is ${process.platform} ${process.arch}. Install easelkit instead of this package.`
  );
}

try {
  module.exports = require('./easelkit.win32-x64-msvc.node');
} catch (err) {
  throw new Error(`cannot load the easelkit binary for ${TARGET}: ${err.message}`, { cause: err });
}
