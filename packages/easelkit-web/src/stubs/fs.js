function notAvailable(path) {
  const err = new Error(`cannot read ${path}: the file system is not available in the browser`);
  err.code = 'ENOTSUP';
  return err;
}

export function readFileSync(path) {
  throw notAvailable(path);
}

export const promises = {
  async readFile(path) {
    throw notAvailable(path);
  },
};

export default { readFileSync, promises };
