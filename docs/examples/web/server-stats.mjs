// Draws web-server-stats.png with easelkit-web. All names and numbers are sample values.
// Run: node docs/examples/web/server-stats.mjs
import { USER, C, page, rect, panel, text, icon, createCanvas, save } from './common.mjs';

function serverStats(createCanvas) {
  const { canvas, ctx } = page(createCanvas, 1000, 460);
  text(ctx, 'Server status', 24, 44, 24, C.text, { bold: true });
  text(ctx, 'Players, performance and staff', 24, 70, 15, C.muted);
  rect(ctx, 896, 34, 10, 10, C.green);
  icon(ctx, 'signal', 862, 30, 20, C.green);
  text(ctx, 'Online', 914, 44, 15);
  rect(ctx, 24, 88, 952, 1, C.line);

  [['Players', '148 / 200'], ['TPS', '19.8'], ['Ping', '24 ms'], ['Uptime', '99.97%']].forEach(([label, value], i) => {
    const x = 24 + i * 240;
    panel(ctx, x, 106, 232, 80);
    text(ctx, label, x + 16, 132, 13, C.muted);
    text(ctx, value, x + 16, 168, 26, C.text, { bold: true });
    icon(ctx, ['users', 'gauge', 'signal', 'clock'][i], x + 188, 118, 28, [C.blue, C.green, C.gold, C.silver][i]);
  });

  panel(ctx, 24, 202, 610, 236);
  text(ctx, 'Players online, last 24 h', 44, 230, 14, C.muted);
  const load = [62, 48, 35, 28, 22, 20, 31, 44, 58, 70, 82, 90, 96, 104, 110, 121, 138, 156, 171, 184, 192, 178, 160, 148];
  for (const level of [0, 50, 100, 150, 200]) {
    const y = 412 - level * 0.8;
    rect(ctx, 76, y, 538, 1, C.line);
    text(ctx, `${level}`, 66, y + 4, 11, C.muted, { align: 'right' });
  }
  load.forEach((n, i) => rect(ctx, 80 + i * 22.2, 412 - n * 0.8, 15, n * 0.8, C.blue));
  ['00h', '06h', '12h', '18h'].forEach((t, i) => text(ctx, t, 80 + i * 133, 428, 11, C.muted));

  panel(ctx, 650, 202, 326, 236);
  text(ctx, 'Staff online', 670, 230, 14, C.muted);
  const staff = [[USER, 'Admin', C.gold], ['Tizon_88', 'Moderator', C.blue], ['PiedraMansa', 'Builder', C.green], ['MarejadaK', 'Helper', C.silver]];
  staff.forEach(([name, role, color], i) => {
    const y = 262 + i * 46;
    icon(ctx, ['crown', 'shield', 'hammer', 'heart'][i], 670, y - 11, 22, color);
    text(ctx, name, 704, y + 5, 15);
    text(ctx, role, 954, y + 5, 13, C.muted, { align: 'right' });
    if (i < 3) rect(ctx, 670, y + 23, 286, 1, C.line);
  });
  return canvas;
}

await save('server-stats', serverStats(createCanvas));
