// Draws discord-profile.png. Names, numbers and dates are sample values.
// Run: node docs/examples/discord-profile.cjs
const { profileCard } = require('easelkit/discord');
const { member, save } = require('./discord-common.cjs');

profileCard({
  ...member,
  tag: '@disgmetidev',
  roles: [{ name: 'Maintainer', color: '#f0b232' }, { name: 'Rustacean', color: '#eb459e' }, { name: 'Early member', color: '#23a559' }],
  bio: 'Writes easelkit, a canvas for Node.js and the browser, in Rust. github.com/disgmetidev',
  stats: [
    { label: 'Level', value: 12 },
    { label: 'Messages', value: 4820 },
    { label: 'Member since', value: '2024' },
    { label: 'Streak', value: '23 days' },
  ],
  accent: '#5865f2',
}).then((canvas) => save('discord-profile.png', canvas));
