// Before:
//   const { createCanvas } = require('canvas');
// After:
const { createCanvas } = require('easelkit');

const canvas = createCanvas(200, 200);
const ctx = canvas.getContext('2d');
ctx.fillStyle = '#264653';
ctx.fillRect(20, 20, 160, 160);
require('node:fs').writeFileSync('migrated.png', canvas.toBuffer());
