// Draws discord-welcome.png. Names, numbers and dates are sample values.
// Run: node docs/examples/discord-welcome.cjs
const { welcomeCard } = require('easelkit/discord');
const { member, save } = require('./discord-common.cjs');

welcomeCard({ ...member, serverName: 'easelkit', memberCount: 1024 }).then((canvas) => save('discord-welcome.png', canvas));
