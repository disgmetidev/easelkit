'use strict';

function fail(code, message, Ctor = Error) {
  const err = new Ctor(message);
  err.code = code;
  return err;
}

function notImplemented(what, phase) {
  return fail('ERR_NOT_IMPLEMENTED', `${what} is not implemented yet (planned for phase ${phase})`);
}

function notSupported(what) {
  return fail('ERR_NOT_IMPLEMENTED', `${what} is not supported`);
}

// Errors from async native tasks arrive as "[ERR_CODE] message".
function withCode(err) {
  const match = /^\[(ERR_[A-Z_]+)\] ([\s\S]*)$/.exec(err && err.message);
  if (match) {
    err.code = match[1];
    err.message = match[2];
  }
  return err;
}

function toDimension(value, name) {
  const n = Number(value);
  if (!Number.isFinite(n) || n < 0) {
    throw fail('ERR_INVALID_SIZE', `${name} must be a non-negative finite number, got ${String(value)}`, RangeError);
  }
  return Math.trunc(n);
}

module.exports = { fail, notImplemented, notSupported, withCode, toDimension };
