// Draws discord-boost.png. Names, numbers and dates are sample values.
// Run: node docs/examples/discord-boost.cjs
const { boostCard } = require('easelkit/discord');
const { member, save } = require('./discord-common.cjs');

boostCard({ ...member, serverName: 'easelkit', boosts: 14, tier: 2 }).then((canvas) => save('discord-boost.png', canvas));
