'use strict';

// Passes explicit file names to node --test, which works on every supported Node version.
const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const files = fs
  .readdirSync(__dirname)
  .filter((name) => name.endsWith('.test.cjs') || name.endsWith('.test.mjs'))
  .map((name) => path.join(__dirname, name));

const result = spawnSync(process.execPath, ['--test', ...process.argv.slice(2), ...files], { stdio: 'inherit' });
process.exit(result.status ?? 1);
