export function fileURLToPath(url) {
  const err = new Error(`cannot open ${url}: file URLs are not available in the browser`);
  err.code = 'ENOTSUP';
  throw err;
}

export default { fileURLToPath };
