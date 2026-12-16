'use strict';

const fs = require('node:fs');
const path = require('node:path');

const SCOPE = '@disgmetidev/easelkit';

// One literal require per binary, so bundlers and audit tools can see what this file may load. A
// local build wins over the installed platform package. Each require has its own `try`, which also
// lets bundlers accept the binaries that are not installed.
const BINARIES = {
  'win32-x64-msvc': [
    () => { try { return require('../easelkit.win32-x64-msvc.node'); } catch (err) { return err; } },
    () => { try { return require('@disgmetidev/easelkit-win32-x64-msvc'); } catch (err) { return err; } },
  ],
  'win32-arm64-msvc': [
    () => { try { return require('../easelkit.win32-arm64-msvc.node'); } catch (err) { return err; } },
    () => { try { return require('@disgmetidev/easelkit-win32-arm64-msvc'); } catch (err) { return err; } },
  ],
  'linux-x64-gnu': [
    () => { try { return require('../easelkit.linux-x64-gnu.node'); } catch (err) { return err; } },
    () => { try { return require('@disgmetidev/easelkit-linux-x64-gnu'); } catch (err) { return err; } },
  ],
  'linux-x64-musl': [
    () => { try { return require('../easelkit.linux-x64-musl.node'); } catch (err) { return err; } },
    () => { try { return require('@disgmetidev/easelkit-linux-x64-musl'); } catch (err) { return err; } },
  ],
  'linux-arm64-gnu': [
    () => { try { return require('../easelkit.linux-arm64-gnu.node'); } catch (err) { return err; } },
    () => { try { return require('@disgmetidev/easelkit-linux-arm64-gnu'); } catch (err) { return err; } },
  ],
  'linux-arm64-musl': [
    () => { try { return require('../easelkit.linux-arm64-musl.node'); } catch (err) { return err; } },
    () => { try { return require('@disgmetidev/easelkit-linux-arm64-musl'); } catch (err) { return err; } },
  ],
};

// musl's ldd is a script or loader that names itself; glibc's does not. Without ldd, look for the
// musl loader.
function detectLibc() {
  try {
    return fs.readFileSync('/usr/bin/ldd', 'latin1').includes('musl') ? 'musl' : 'glibc';
  } catch {
    try {
      return fs.readdirSync('/lib').some((name) => name.startsWith('ld-musl-')) ? 'musl' : 'glibc';
    } catch {
      return 'glibc';
    }
  }
}

// The likeliest build comes first. On Linux the other libc is still tried, in case detection is wrong.
function candidates(libc) {
  const target = `${process.platform}-${process.arch}`;
  if (process.platform === 'win32') return [`${target}-msvc`];
  if (process.platform !== 'linux') return [];
  const keys = [`${target}-gnu`, `${target}-musl`];
  return libc === 'musl' ? keys.reverse() : keys;
}

function notFound(message) {
  const err = new Error(message);
  err.code = 'ERR_NATIVE_BINARY_NOT_FOUND';
  return err;
}

function load() {
  const libc = process.platform === 'linux' ? detectLibc() : null;
  const system = `platform ${process.platform}, arch ${process.arch}, libc ${libc ?? 'not applicable'}`;
  const keys = candidates(libc).filter((key) => key in BINARIES);

  const custom = process.env.EASELKIT_NATIVE_PATH;
  if (custom) {
    try {
      return { key: keys[0] ?? null, binding: require(path.resolve(custom)) };
    } catch (err) {
      throw notFound(`easelkit cannot load EASELKIT_NATIVE_PATH "${custom}" (${system}): ${err.message}`);
    }
  }

  const tried = [];
  for (const key of keys) {
    for (const loader of BINARIES[key]) {
      const binding = loader();
      if (!(binding instanceof Error)) return { key, binding };
      tried.push(`${key}: ${binding.code || binding.message}`);
    }
  }

  if (!keys.length) throw notFound(`easelkit has no native binary for this system (${system})`);
  throw notFound(
    `easelkit could not load its native binary (${system})\nMissing package: ${SCOPE}-${keys[0]}\nTried:\n  ${tried.join('\n  ')}`,
  );
}

const { key, binding } = load();

module.exports = binding;
module.exports.platformKey = () => key;
