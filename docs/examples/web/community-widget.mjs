// Draws web-community-widget.png with easelkit-web. All names and numbers are sample values.
// Run: node docs/examples/web/community-widget.mjs
import { USER, C, page, rect, panel, text, icon, logo, createCanvas, avatar, save } from './common.mjs';

function communityWidget(createCanvas, avatar) {
  const { canvas, ctx } = page(createCanvas, 1000, 440);
  logo(ctx, 24, 24, 48, C.text);
  text(ctx, 'easelkit community', 86, 44, 24, C.text, { bold: true });
  text(ctx, '312 online, 1024 members', 86, 70, 14, C.muted);
  icon(ctx, 'users', 944, 32, 32, C.muted);

  panel(ctx, 24, 92, 468, 324);
  const members = [[USER, '12,840'], ['Tizon_88', '9,710'], ['PiedraMansa', '8,125'], ['MarejadaK', '6,410'], ['cobre_frio', '5,230']];
  text(ctx, 'Most active', 44, 122, 14, C.muted);
  members.forEach(([name, points], i) => {
    const y = 160 + i * 52;
    if (i < 3) icon(ctx, 'trophy', 40, y - 11, 22, [C.gold, C.silver, C.bronze][i]);
    else text(ctx, `${i + 1}`, 46, y + 5, 15, C.muted);
    if (i === 0) ctx.drawImage(avatar, 74, y - 15, 30, 30);
    else rect(ctx, 74, y - 15, 30, 30, [C.blue, C.green, C.bronze, C.silver][i - 1]);
    text(ctx, name, 118, y + 5, 15);
    text(ctx, points, 470, y + 5, 15, C.muted, { align: 'right' });
    if (i < 4) rect(ctx, 44, y + 26, 428, 1, C.line);
  });

  panel(ctx, 508, 92, 468, 324);
  icon(ctx, 'chat', 528, 106, 22, C.blue);
  text(ctx, 'Messages this week', 558, 122, 14, C.muted);
  const days = [['Mon', 420], ['Tue', 610], ['Wed', 530], ['Thu', 780], ['Fri', 940], ['Sat', 1180], ['Sun', 860]];
  days.forEach(([day, count], i) => {
    const h = count / 5.5;
    const x = 536 + i * 62;
    rect(ctx, x, 378 - h, 34, h, C.blue);
    text(ctx, `${count}`, x + 17, 370 - h, 11, C.muted, { align: 'center' });
    text(ctx, day, x + 17, 398, 12, C.muted, { align: 'center' });
  });
  return canvas;
}

await save('community-widget', communityWidget(createCanvas, avatar));
