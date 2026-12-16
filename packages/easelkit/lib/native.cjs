'use strict';

const SCOPE = '@disgmetidev/easelkit';

// Every binary has its own literal require, so the files this module can load are visible without
// running it. For each, a local build wins over the installed platform package. Linux tries glibc
// first: a binary built for the other libc fails to load and the next one is used.
// The `try` sits around each require so that bundlers accept the binaries that are not installed.
const BINARIES = {
  'win32-x64': [
    ['win32-x64-msvc', () => { try { return require('../easelkit.win32-x64-msvc.node'); } catch (err) { return err; } }],
    ['win32-x64-msvc', () => { try { return require('@disgmetidev/easelkit-win32-x64-msvc'); } catch (err) { return err; } }],
  ],
  'win32-arm64': [
    ['win32-arm64-msvc', () => { try { return require('../easelkit.win32-arm64-msvc.node'); } catch (err) { return err; } }],
    ['win32-arm64-msvc', () => { try { return require('@disgmetidev/easelkit-win32-arm64-msvc'); } catch (err) { return err; } }],
  ],
  'linux-x64': [
    ['linux-x64-gnu', () => { try { return require('../easelkit.linux-x64-gnu.node'); } catch (err) { return err; } }],
    ['linux-x64-gnu', () => { try { return require('@disgmetidev/easelkit-linux-x64-gnu'); } catch (err) { return err; } }],
    ['linux-x64-musl', () => { try { return require('../easelkit.linux-x64-musl.node'); } catch (err) { return err; } }],
    ['linux-x64-musl', () => { try { return require('@disgmetidev/easelkit-linux-x64-musl'); } catch (err) { return err; } }],
  ],
  'linux-arm64': [
    ['linux-arm64-gnu', () => { try { return require('../easelkit.linux-arm64-gnu.node'); } catch (err) { return err; } }],
    ['linux-arm64-gnu', () => { try { return require('@disgmetidev/easelkit-linux-arm64-gnu'); } catch (err) { return err; } }],
    ['linux-arm64-musl', () => { try { return require('../easelkit.linux-arm64-musl.node'); } catch (err) { return err; } }],
    ['linux-arm64-musl', () => { try { return require('@disgmetidev/easelkit-linux-arm64-musl'); } catch (err) { return err; } }],
  ],
};

function load() {
  const target = `${process.platform}-${process.arch}`;
  const tried = [];
  for (const [key, loader] of BINARIES[target] ?? []) {
    const binding = loader();
    if (!(binding instanceof Error)) return { key, binding };
    tried.push(`${key}: ${binding.code || binding.message}`);
  }

  const err = new Error(
    `easelkit has no native binary for ${target}` +
      (tried.length ? ` (expected a ${SCOPE}-* package)\nTried:\n  ${tried.join('\n  ')}` : ''),
  );
  err.code = 'ERR_NATIVE_BINARY_NOT_FOUND';
  throw err;
}

const { key, binding } = load();

module.exports = binding;
module.exports.platformKey = () => key;
