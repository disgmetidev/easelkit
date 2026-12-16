// Sample member, fonts and file writing shared by the discord-*.cjs files in this folder.
const fs = require('node:fs');
const path = require('node:path');
const { GlobalFonts } = require('easelkit');

GlobalFonts.loadFontsFromDir(path.join(__dirname, '..', '..', 'test', 'fixtures', 'fonts'));

const images = path.join(__dirname, '..', 'images');
const member = {
  username: 'disgmetidev',
  avatar: fs.readFileSync(path.join(images, 'avatar.png')),
  fontFamily: '"DejaVu Sans"',
  status: 'online',
};

async function save(file, canvas) {
  fs.writeFileSync(path.join(images, file), await canvas.encode('image/png'));
  console.log(`${file} ${canvas.width}x${canvas.height}`);
}

module.exports = { member, save };
