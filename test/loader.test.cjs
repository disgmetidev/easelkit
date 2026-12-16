'use strict';

const test = require('node:test');
const assert = require('node:assert');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const root = path.join(__dirname, '..', 'packages', 'easelkit');
const local = path.join(root, `easelkit.${require(root).platform}.node`);

function load(nativePath) {
  const script = `console.log(require(${JSON.stringify(root)}).createCanvas(2, 2).toBuffer('image/png').length)`;
  return spawnSync(process.execPath, ['-e', script], { env: { ...process.env, EASELKIT_NATIVE_PATH: nativePath }, encoding: 'utf8' });
}

test('EASELKIT_NATIVE_PATH loads the given binary', { skip: !require('node:fs').existsSync(local) }, () => {
  const run = load(local);
  assert.strictEqual(run.status, 0, run.stderr);
  assert.ok(Number(run.stdout) > 0);
});

test('EASELKIT_NATIVE_PATH that does not exist fails with the path and the system', () => {
  const run = load(path.join(root, 'missing.node'));
  assert.notStrictEqual(run.status, 0);
  assert.match(run.stderr, /cannot load EASELKIT_NATIVE_PATH ".*missing\.node" \(platform \w+, arch \w+, libc /);
});
