'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { createCanvas } = require('../packages/easelkit');
const { assertMatchesFixture } = require('./helpers/compare.cjs');
const scenes = require('./helpers/scenes.cjs');

function render(width, height, draw) {
  const canvas = createCanvas(width, height);
  draw(canvas.getContext('2d'));
  return canvas;
}

test('shapes', () => {
  assertMatchesFixture(assert, render(200, 140, scenes.shapes), 'shapes');
});

test('gradients', () => {
  assertMatchesFixture(assert, render(200, 150, scenes.gradients), 'gradients', { tolerance: 1 });
});

test('strokes', () => {
  assertMatchesFixture(assert, render(200, 140, scenes.strokes), 'strokes');
});

test('clipping', () => {
  assertMatchesFixture(assert, render(200, 140, scenes.clipping), 'clipping');
});

const MODES = [
  'source-over', 'source-in', 'source-out', 'source-atop', 'destination-over', 'destination-in',
  'destination-out', 'destination-atop', 'lighter', 'copy', 'xor', 'multiply',
  'screen', 'overlay', 'darken', 'lighten', 'color-dodge', 'color-burn', 'hard-light', 'soft-light',
  'difference', 'exclusion', 'hue', 'saturation', 'color', 'luminosity',
];

test('composite operations', () => {
  const canvas = render(300, 250, (ctx) => scenes.composite(ctx, MODES));
  assertMatchesFixture(assert, canvas, 'composite', { tolerance: 1 });
});

test('a fixture mismatch is reported with the number of differing pixels', { skip: process.env.UPDATE_FIXTURES === '1' }, () => {
  const canvas = render(200, 140, scenes.shapes);
  canvas.getContext('2d').fillRect(0, 0, 3, 3);
  assert.throws(() => assertMatchesFixture(assert, canvas, 'shapes'), /pixels differ/);
});
