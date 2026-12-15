'use strict';

const path = require('node:path');
const { GlobalFonts } = require('../../packages/easelkit');

const FONT_DIR = path.join(__dirname, '..', 'fixtures', 'fonts');

function registerTestFonts() {
  for (const file of ['DejaVuSans.ttf', 'DejaVuSans-Bold.ttf', 'DejaVuSans-Oblique.ttf']) {
    GlobalFonts.registerFromPath(path.join(FONT_DIR, file));
  }
}

module.exports = { registerTestFonts, FONT_DIR };
