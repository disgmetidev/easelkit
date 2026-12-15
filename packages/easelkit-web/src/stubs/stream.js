export class Readable {
  static from() {
    const err = new Error('streams are not available in the browser build; use toBuffer() or encode()');
    err.code = 'ERR_NOT_IMPLEMENTED';
    throw err;
  }
}

export default { Readable };
