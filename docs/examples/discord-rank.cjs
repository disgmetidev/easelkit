// Draws discord-rank.png. Names, numbers and dates are sample values.
// Run: node docs/examples/discord-rank.cjs
const { rankCard } = require('easelkit/discord');
const { member, save } = require('./discord-common.cjs');

rankCard({ ...member, level: 12, xp: 1840, requiredXp: 2400, rank: 1 }).then((canvas) => save('discord-rank.png', canvas));
