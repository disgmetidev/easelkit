import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const repo = join(root, '..', '..');
const wasmInput = join(repo, 'target', 'wasm32-unknown-unknown', 'wasm', 'easelkit_wasm.wasm');

execFileSync('cargo', ['build', '-p', 'easelkit-wasm', '--target', 'wasm32-unknown-unknown', '--profile', 'wasm'], { cwd: repo, stdio: 'inherit' });
rmSync(join(root, 'wasm'), { recursive: true, force: true });
rmSync(join(root, 'dist'), { recursive: true, force: true });
execFileSync('wasm-bindgen', ['--target', 'web', '--out-dir', join(root, 'wasm'), '--typescript', wasmInput], { stdio: 'inherit' });
mkdirSync(join(root, 'dist'), { recursive: true });

const { version } = JSON.parse(readFileSync(join(repo, 'packages', 'easelkit', 'package.json'), 'utf8'));
const stub = (name) => join(root, 'src', 'stubs', `${name}.js`);
const alias = {
    'node:fs': stub('fs'),
  'node:url': stub('url'),
  'node:stream': stub('stream'),
  'node:path': stub('path'),
};

await build({
  entryPoints: [join(root, 'src', 'index.js')],
  outfile: join(root, 'dist', 'index.js'),
  bundle: true,
  format: 'esm',
  target: 'es2022',
  platform: 'browser',
  minify: false,
  legalComments: 'none',
  inject: [join(root, 'src', 'buffer-global.js')],
  plugins: [
    {
      name: 'easelkit-aliases',
      setup(b) {
        b.onResolve({ filter: /(^|\/)native\.cjs$/ }, () => ({ path: join(root, 'src', 'native.js') }));
        b.onResolve({ filter: /^node:/ }, (args) => (args.path in alias ? { path: alias[args.path] } : null));
        // Only the version is read from the Node package.json; the rest would put its URLs in the bundle.
        b.onResolve({ filter: /package\.json$/ }, () => ({ path: 'package.json', namespace: 'version' }));
        b.onLoad({ filter: /.*/, namespace: 'version' }, () => ({ contents: JSON.stringify({ version }), loader: 'json' }));
      },
    },
  ],
});

copyFileSync(join(root, 'wasm', 'easelkit_wasm_bg.wasm'), join(root, 'dist', 'easelkit_wasm_bg.wasm'));

// The types are the Node package's, minus what the browser build does not have: streams, platform, the default export.
const nodeTypes = readFileSync(join(repo, 'packages', 'easelkit', 'index.d.ts'), 'utf8');
const header = `/** Binary data: a Uint8Array that also has the Buffer methods easelkit's own code needs. */
export interface Buffer extends Uint8Array {
  toString(encoding?: 'utf8' | 'utf-8' | 'latin1' | 'binary' | 'base64' | 'hex'): string;
}

`;
const webTypes = nodeTypes
  .replace('/// <reference types="node" />\n', '')
  .replace("import type { Readable } from 'node:stream';\n", header)
  .replace(/  createPNGStream[^\n]*\n  createJPEGStream[^\n]*\n[^\n]*\n  createPDFStream[^\n]*\n/, '')
  .replace(/\/\*\* Identifier of the platform binary[\s\S]*?export const platform[^\n]*\n/, '')
  .replace(/\ndeclare const easelkit[\s\S]*$/, '\n');
writeFileSync(join(root, 'index.d.ts'), webTypes);
