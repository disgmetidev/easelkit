// Writes the sample cards used in the README to docs/images. Run: node docs/examples/discord-cards.cjs
// Names, numbers and dates are sample values.
const fs = require('node:fs');
const path = require('node:path');
const { GlobalFonts } = require('../../packages/easelkit');
const cards = require('../../packages/easelkit/discord/index.cjs');

GlobalFonts.loadFontsFromDir(path.join(__dirname, '..', '..', 'test', 'fixtures', 'fonts'));

const images = path.join(__dirname, '..', 'images');
const avatar = fs.readFileSync(path.join(images, 'avatar.png'));
const base = { username: 'disgmetidev', avatar, fontFamily: '"DejaVu Sans"', status: 'online' };

const jobs = {
  welcome: () => cards.welcomeCard({ ...base, serverName: 'easelkit', memberCount: 1024 }),
  boost: () => cards.boostCard({ ...base, serverName: 'easelkit', boosts: 14, tier: 2 }),
  'level-up': () => cards.levelUpCard({ ...base, level: 12, previousLevel: 11, reward: 'Maintainer role' }),
  rank: () => cards.rankCard({ ...base, level: 12, xp: 1840, requiredXp: 2400, rank: 1 }),
  profile: () =>
    cards.profileCard({
      ...base,
      tag: '@disgmetidev',
      status: 'online',
      roles: [{ name: 'Maintainer', color: '#f0b232' }, { name: 'Rustacean', color: '#eb459e' }, { name: 'Early member', color: '#23a559' }],
      bio: 'Writes easelkit, a canvas for Node.js and the browser, in Rust. github.com/disgmetidev',
      stats: [
        { label: 'Level', value: 12 },
        { label: 'Messages', value: 4820 },
        { label: 'Member since', value: '2024' },
        { label: 'Streak', value: '23 days' },
      ],
      accent: '#5865f2',
    }),
};

(async () => {
  for (const [name, make] of Object.entries(jobs)) {
    const canvas = await make();
    const file = path.join(images, `discord-${name}.png`);
    fs.writeFileSync(file, await canvas.encode('image/png'));
    console.log(`${path.relative(process.cwd(), file)} ${canvas.width}x${canvas.height}`);
  }
})();
