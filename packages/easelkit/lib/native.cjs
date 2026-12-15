'use strict';

const fs = require('node:fs');
const path = require('node:path');

const SCOPE = '@disgmetidev/easelkit';

function isMusl() {
  try {
    const header = process.report.getReport().header;
    return !header.glibcVersionRuntime;
  } catch {
    try {
      return fs.readdirSync('/lib').some((name) => name.startsWith('ld-musl-'));
    } catch {
      return false;
    }
  }
}

function platformKey() {
  const { platform, arch } = process;
  switch (platform) {
    case 'win32':
      if (arch === 'x64' || arch === 'arm64') return `win32-${arch}-msvc`;
      break;
    case 'darwin':
      if (arch === 'x64' || arch === 'arm64') return `darwin-${arch}`;
      break;
    case 'linux':
      if (arch === 'x64' || arch === 'arm64') return `linux-${arch}-${isMusl() ? 'musl' : 'gnu'}`;
      break;
  }
  return null;
}

function load() {
  const tried = [];
  const attempt = (loader, label) => {
    try {
      return loader();
    } catch (err) {
      tried.push(`${label}: ${err.code || err.message}`);
      return null;
    }
  };

  if (process.env.EASELKIT_NATIVE_PATH) {
    const binding = attempt(() => require(process.env.EASELKIT_NATIVE_PATH), 'EASELKIT_NATIVE_PATH');
    if (binding) return binding;
  }

  const key = platformKey();
  if (key) {
    const local = path.join(__dirname, '..', `easelkit.${key}.node`);
    if (fs.existsSync(local)) {
      const binding = attempt(() => require(local), local);
      if (binding) return binding;
    }
    const binding = attempt(() => require(`${SCOPE}-${key}`), `${SCOPE}-${key}`);
    if (binding) return binding;
  }

  const err = new Error(
    `easelkit has no native binary for ${process.platform}-${process.arch}` +
      (key ? ` (expected ${SCOPE}-${key})` : '') +
      (tried.length ? `\nTried:\n  ${tried.join('\n  ')}` : ''),
  );
  err.code = 'ERR_NATIVE_BINARY_NOT_FOUND';
  throw err;
}

module.exports = load();
module.exports.platformKey = platformKey;
