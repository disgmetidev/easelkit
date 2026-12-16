// Draws discord-level-up.png. Names, numbers and dates are sample values.
// Run: node docs/examples/discord-level-up.cjs
const { levelUpCard } = require('easelkit/discord');
const { member, save } = require('./discord-common.cjs');

levelUpCard({ ...member, level: 12, previousLevel: 11, reward: 'Maintainer role' }).then((canvas) => save('discord-level-up.png', canvas));
