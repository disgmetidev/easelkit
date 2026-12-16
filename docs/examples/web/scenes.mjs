// Drawing code for the easelkit-web gallery. It only needs `createCanvas` and Canvas 2D calls,
// so the same functions run in a page and in Node. All names and numbers are sample values.
const FONT = '"DejaVu Sans"';
const TAU = Math.PI * 2;
const USER = 'disgmetidev';

const C = {
  bg: '#111214',
  panel: '#191a1e',
  line: '#2e3036',
  text: '#e2e2e2',
  muted: '#85878e',
  gold: '#b8964a',
  silver: '#8d929b',
  bronze: '#8a6242',
  green: '#6f9a68',
  red: '#a8605a',
  blue: '#64809c',
};

function page(createCanvas, width, height, color = C.bg) {
  const canvas = createCanvas(width, height);
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = color;
  ctx.fillRect(0, 0, width, height);
  return { canvas, ctx };
}

function rect(ctx, x, y, w, h, color) {
  ctx.fillStyle = color;
  ctx.fillRect(x, y, w, h);
}

function panel(ctx, x, y, w, h, border = C.line, fill = C.panel) {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, 6);
  ctx.fillStyle = fill;
  ctx.fill();
  ctx.strokeStyle = border;
  ctx.lineWidth = 2;
  ctx.stroke();
}

function text(ctx, value, x, y, size, color = C.text, { bold = false, align = 'left', max } = {}) {
  let s = size;
  const font = () => `${bold ? 'bold ' : ''}${s}px ${FONT}`;
  ctx.font = font();
  while (max && s > 8 && ctx.measureText(value).width > max) {
    s -= 1;
    ctx.font = font();
  }
  ctx.fillStyle = color;
  ctx.textAlign = align;
  ctx.textBaseline = 'alphabetic';
  ctx.fillText(value, x, y);
}

// ---- game server ----------------------------------------------------------

export function serverStats(createCanvas) {
  const { canvas, ctx } = page(createCanvas, 1000, 460);
  text(ctx, 'Server status', 24, 44, 24, C.text, { bold: true });
  text(ctx, 'Players, performance and staff', 24, 70, 15, C.muted);
  rect(ctx, 896, 34, 10, 10, C.green);
  text(ctx, 'Online', 914, 44, 15);
  rect(ctx, 24, 88, 952, 1, C.line);

  [['Players', '148 / 200'], ['TPS', '19.8'], ['Ping', '24 ms'], ['Uptime', '99.97%']].forEach(([label, value], i) => {
    const x = 24 + i * 240;
    panel(ctx, x, 106, 232, 80);
    text(ctx, label, x + 16, 132, 13, C.muted);
    text(ctx, value, x + 16, 168, 26, C.text, { bold: true });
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
    rect(ctx, 670, y - 13, 4, 26, color);
    text(ctx, name, 686, y + 5, 15);
    text(ctx, role, 954, y + 5, 13, C.muted, { align: 'right' });
    if (i < 3) rect(ctx, 670, y + 23, 286, 1, C.line);
  });
  return canvas;
}

// ---- valorant profile -----------------------------------------------------

function table(ctx, x, y, width, columns, rows) {
  columns.forEach(([label, offset, align]) => text(ctx, label, x + offset, y, 12, C.muted, { align }));
  rect(ctx, x, y + 10, width, 1, C.line);
  rows.forEach((row, r) => {
    const top = y + 36 + r * 34;
    row.forEach(([value, color], i) => text(ctx, value, x + columns[i][1], top, 15, color, { align: columns[i][2] }));
    rect(ctx, x, top + 12, width, 1, C.line);
  });
}

export function valorantStats(createCanvas, avatar) {
  const { canvas, ctx } = page(createCanvas, 1000, 540);
  ctx.drawImage(avatar, 24, 24, 72, 72);
  text(ctx, USER, 114, 56, 24, C.text, { bold: true });
  text(ctx, 'VALORANT, competitive', 114, 82, 14, C.muted);
  text(ctx, 'Diamond 2', 976, 56, 22, C.text, { bold: true, align: 'right' });
  text(ctx, '64 RR', 976, 82, 14, C.muted, { align: 'right' });

  [['ACS', '243'], ['K / D', '1.21'], ['ADR', '156'], ['Headshot', '27%'], ['Win rate', '54%']].forEach(([label, value], i) => {
    const x = 24 + i * 192;
    panel(ctx, x, 116, 184, 76);
    text(ctx, label, x + 16, 142, 13, C.muted);
    text(ctx, value, x + 16, 176, 24, C.text, { bold: true });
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

// ---- season summary -------------------------------------------------------

export function seasonSummary(createCanvas) {
  const { canvas, ctx } = page(createCanvas, 1000, 440);
  text(ctx, 'Season 4', 24, 44, 24, C.text, { bold: true });
  text(ctx, 'Score per match and results', 24, 70, 14, C.muted);

  panel(ctx, 24, 92, 630, 324);
  const scores = [42, 55, 48, 61, 58, 73, 66, 80, 62, 78, 90, 84, 88, 96];
  for (const level of [0, 25, 50, 75, 100]) {
    const y = 384 - level * 2.6;
    rect(ctx, 74, y, 556, 1, C.line);
    text(ctx, `${level}`, 64, y + 4, 11, C.muted, { align: 'right' });
  }
  ctx.beginPath();
  scores.forEach((v, i) => ctx.lineTo(84 + i * 41, 384 - v * 2.6));
  ctx.strokeStyle = C.blue;
  ctx.lineWidth = 2;
  ctx.stroke();
  scores.forEach((v, i) => rect(ctx, 81 + i * 41, 381 - v * 2.6, 6, 6, C.text));

  panel(ctx, 670, 92, 306, 324);
  const results = [['Wins', 268, C.green], ['Losses', 121, C.red], ['Draws', 29, C.silver]];
  results.forEach(([label, count, color], i) => {
    const y = 130 + i * 70;
    text(ctx, label, 692, y, 14, C.muted);
    text(ctx, `${count}`, 954, y, 18, C.text, { bold: true, align: 'right' });
    rect(ctx, 692, y + 14, 262, 10, C.line);
    rect(ctx, 692, y + 14, (262 * count) / 418, 10, color);
  });
  rect(ctx, 692, 344, 262, 1, C.line);
  text(ctx, 'Total', 692, 378, 14, C.muted);
  text(ctx, '418', 954, 378, 18, C.text, { bold: true, align: 'right' });
  return canvas;
}

// ---- animated article header ----------------------------------------------

const HEADLINE = ['I wanted the same pixels', 'on my server', 'and in my page.'];

/** `time` is in seconds. The headline is typed out, then the byline appears. */
export function articleHeader(createCanvas, avatar, time = Infinity) {
  const ink = '#1f1e1b';
  const soft = '#6d6a62';
  const { canvas, ctx } = page(createCanvas, 1000, 525, '#f1eee6');
  text(ctx, 'NOTES ON RENDERING', 64, 80, 17, soft, { bold: true });
  text(ctx, 'December 2026', 936, 80, 17, soft, { align: 'right' });
  rect(ctx, 64, 102, 872, 2, ink);

  const total = HEADLINE.join('').length;
  const typed = Math.min(Math.max(Math.floor((time - 0.3) * 18), 0), total);
  const typing = typed < total;
  const blink = typing || Math.floor(time * 2) % 2 === 0;
  let start = 0;
  HEADLINE.forEach((line, i) => {
    const y = 190 + i * 70;
    const shown = line.slice(0, Math.max(typed - start, 0));
    text(ctx, shown, 64, y, 54, ink, { bold: true });
    const here = typed >= start && (typed < start + line.length || i === HEADLINE.length - 1);
    if (here && blink && time !== Infinity) rect(ctx, 68 + ctx.measureText(shown).width, y - 44, 4, 52, ink);
    start += line.length;
  });

  if (!typing) {
    rect(ctx, 64, 392, 872, 1, '#c9c4b8');
    ctx.drawImage(avatar, 64, 418, 60, 60);
    text(ctx, USER, 142, 443, 21, ink, { bold: true });
    text(ctx, 'github.com/disgmetidev', 142, 473, 16, soft);
    text(ctx, '6 min read', 936, 456, 17, soft, { align: 'right' });
  }
  return canvas;
}

// ---- collectible card -----------------------------------------------------

export function collectibleCard(createCanvas, avatar) {
  const ink = '#2a2620';
  const { canvas, ctx } = page(createCanvas, 600, 840, '#cdbb93');
  rect(ctx, 22, 22, 556, 796, '#ece3cc');
  text(ctx, USER, 46, 78, 32, ink, { bold: true, max: 360 });
  text(ctx, 'HP 120', 554, 78, 24, '#8c3b30', { bold: true, align: 'right' });
  rect(ctx, 46, 96, 508, 2, ink);

  rect(ctx, 46, 116, 508, 400, ink);
  ctx.drawImage(avatar, 0, 56, 512, 400, 52, 122, 496, 388);
  text(ctx, 'Rust programmer. Draws rectangles for a living.', 300, 544, 14, '#6d6655', { align: 'center' });

  const moves = [['Borrow Check', 'No data race gets past this turn.', '60'], ['Cargo Build', 'Ship it to npm and to the browser.', '90']];
  moves.forEach(([name, about, damage], i) => {
    const y = 574 + i * 92;
    rect(ctx, 46, y, 508, 1, '#b5a987');
    text(ctx, name, 46, y + 36, 22, ink, { bold: true });
    text(ctx, about, 46, y + 64, 15, '#6d6655');
    text(ctx, damage, 554, y + 50, 32, ink, { bold: true, align: 'right' });
  });
  rect(ctx, 46, 758, 508, 2, ink);
  text(ctx, '001 / 151', 46, 792, 14, '#6d6655');
  text(ctx, 'easelkit-web', 554, 792, 14, '#6d6655', { align: 'right' });
  return canvas;
}

// ---- community widget -----------------------------------------------------

export function communityWidget(createCanvas, avatar) {
  const { canvas, ctx } = page(createCanvas, 1000, 440);
  text(ctx, 'easelkit community', 24, 44, 24, C.text, { bold: true });
  text(ctx, '312 online, 1024 members', 24, 70, 14, C.muted);

  panel(ctx, 24, 92, 468, 324);
  const members = [[USER, '12,840'], ['Tizon_88', '9,710'], ['PiedraMansa', '8,125'], ['MarejadaK', '6,410'], ['cobre_frio', '5,230']];
  text(ctx, 'Most active', 44, 122, 14, C.muted);
  members.forEach(([name, points], i) => {
    const y = 160 + i * 52;
    text(ctx, `${i + 1}`, 44, y + 5, 15, C.muted);
    if (i === 0) ctx.drawImage(avatar, 74, y - 15, 30, 30);
    else rect(ctx, 74, y - 15, 30, 30, [C.blue, C.green, C.bronze, C.silver][i - 1]);
    text(ctx, name, 118, y + 5, 15);
    text(ctx, points, 470, y + 5, 15, C.muted, { align: 'right' });
    if (i < 4) rect(ctx, 44, y + 26, 428, 1, C.line);
  });

  panel(ctx, 508, 92, 468, 324);
  text(ctx, 'Messages this week', 528, 122, 14, C.muted);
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

export const scenes = {
  'server-stats': serverStats,
  'valorant-stats': valorantStats,
  'season-summary': seasonSummary,
  'collectible-card': collectibleCard,
  'community-widget': communityWidget,
};

export const animations = {
  'article-header': { draw: articleHeader, fps: 12, seconds: 7 },
};
