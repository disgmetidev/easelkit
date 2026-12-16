// Draws web-valorant-stats.png with easelkit-web. All names and numbers are sample values.
// Run: node docs/examples/web/valorant-stats.mjs
import { USER, C, page, rect, panel, text, icon, createCanvas, avatar, save } from './common.mjs';

function table(ctx, x, y, width, columns, rows) {
  columns.forEach(([label, offset, align]) => text(ctx, label, x + offset, y, 12, C.muted, { align }));
  rect(ctx, x, y + 10, width, 1, C.line);
  rows.forEach((row, r) => {
    const top = y + 36 + r * 34;
    row.forEach(([value, color], i) => text(ctx, value, x + columns[i][1], top, 15, color, { align: columns[i][2] }));
    rect(ctx, x, top + 12, width, 1, C.line);
  });
}

function valorantStats(createCanvas, avatar) {
  const { canvas, ctx } = page(createCanvas, 1000, 540);
  ctx.drawImage(avatar, 24, 24, 72, 72);
  text(ctx, USER, 114, 56, 24, C.text, { bold: true });
  text(ctx, 'VALORANT, competitive', 114, 82, 14, C.muted);
  text(ctx, 'Diamond 2', 976, 56, 22, C.text, { bold: true, align: 'right' });
  icon(ctx, 'diamond', 794, 31, 34, '#a78bd0');
  text(ctx, '64 RR', 976, 82, 14, C.muted, { align: 'right' });

  [['ACS', '243'], ['K / D', '1.21'], ['ADR', '156'], ['Headshot', '27%'], ['Win rate', '54%']].forEach(([label, value], i) => {
    const x = 24 + i * 192;
    panel(ctx, x, 116, 184, 76);
    text(ctx, label, x + 16, 142, 13, C.muted);
    text(ctx, value, x + 16, 176, 24, C.text, { bold: true });
    icon(ctx, ['burst', 'swords', 'crosshair', 'head', 'trophy'][i], x + 144, 128, 26, '#c0605c');
  });

  panel(ctx, 24, 208, 468, 144);
  const agents = [['Jett', '64', '58%', '1.34'], ['Omen', '41', '54%', '1.12'], ['Sova', '27', '48%', '1.05']];
  table(ctx, 44, 236, 428, [['Agent', 0, 'left'], ['Matches', 220, 'right'], ['Win rate', 328, 'right'], ['K/D', 428, 'right']],
    agents.map(([a, m, w, kd]) => [[a, C.text], [m, C.text], [w, C.muted], [kd, C.muted]]));

  panel(ctx, 24, 368, 468, 148);
  const weapons = [['Vandal', '1284', '31%'], ['Phantom', '902', '28%'], ['Operator', '311', '12%']];
  table(ctx, 44, 396, 428, [['Weapon', 0, 'left'], ['Kills', 300, 'right'], ['HS', 428, 'right']],
    weapons.map(([w, k, h]) => [[w, C.text], [k, C.text], [h, C.muted]]));

  panel(ctx, 508, 208, 468, 308);
  const matches = [['Ascent', 'Jett', '13 - 8', '24/11/5'], ['Bind', 'Jett', '13 - 11', '19/17/8'], ['Haven', 'Omen', '9 - 13', '14/18/4'], ['Lotus', 'Jett', '13 - 5', '22/9/7'], ['Split', 'Sova', '11 - 13', '18/19/6'], ['Sunset', 'Omen', '13 - 9', '16/13/11'], ['Ascent', 'Jett', '13 - 10', '21/15/3']];
  table(ctx, 528, 236, 428, [['Map', 0, 'left'], ['Agent', 120, 'left'], ['Score', 290, 'right'], ['K/D/A', 428, 'right']],
    matches.map(([map, agent, score, kda]) => {
      const [ours, theirs] = score.split(' - ').map(Number);
      return [[map, C.text], [agent, C.muted], [score, ours > theirs ? C.green : C.red], [kda, C.muted]];
    }));
  return canvas;
}

await save('valorant-stats', valorantStats(createCanvas, avatar));
