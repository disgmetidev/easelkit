// Draws an animated level-up card frame by frame with easelkit and writes docs/images/discord-level-up.gif.
// easelkit encodes PNG, JPEG, SVG and PDF but not GIF, so the frames are joined by ffmpeg, which must be on PATH.
// Run: node docs/examples/discord-animation.cjs
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { createCanvas, GlobalFonts } = require('../../packages/easelkit');
const { loadAvatar, drawAvatar, roundRect, progressBar, fitText } = require('../../packages/easelkit/discord/index.cjs');

GlobalFonts.loadFontsFromDir(path.join(__dirname, '..', '..', 'test', 'fixtures', 'fonts'));
const FONT = '"DejaVu Sans"';

const W = 640;
const H = 220;
const FPS = 15;
const DURATION = 4.8;
const BURST = 2.0;
const ACCENT = '#f0b232';
const BG = '#1e1f22';
const LEVEL = 11;
const REQUIRED = 2400;
const START_XP = 1400;
const TAU = Math.PI * 2;
const COLORS = [ACCENT, '#5865f2', '#eb459e', '#23a559', '#ffffff'];

const clamp = (v) => Math.min(Math.max(v, 0), 1);
const easeOut = (t) => 1 - (1 - t) ** 3;
const easeBack = (t) => 1 + 2.70158 * (t - 1) ** 3 + 1.70158 * (t - 1) ** 2;
const alpha = (a) => `rgba(240, 178, 50, ${a})`;

function seeded(seed) {
  let s = seed;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
}

const rand = seeded(7);
const confetti = Array.from({ length: 70 }, () => {
  const angle = rand() * TAU;
  const speed = 160 + rand() * 420;
  return {
    vx: Math.cos(angle) * speed,
    vy: Math.sin(angle) * speed - 140,
    spin: (rand() - 0.5) * 14,
    turn: rand() * TAU,
    size: 6 + rand() * 8,
    round: rand() < 0.3,
    color: COLORS[Math.floor(rand() * COLORS.length)],
    life: 1.4 + rand() * 0.8,
  };
});

const CX = 100;
const CY = H / 2;
const R = 70;
const LEFT = CX + R + 34;
const RIGHT = W - 30;

// Everything that does not move: card, blurred avatar, shade, dots.
function makeBackdrop(avatar) {
  const canvas = createCanvas(W, H);
  const ctx = canvas.getContext('2d');
  ctx.beginPath();
  ctx.roundRect(0, 0, W, H, 22);
  ctx.clip();
  ctx.fillStyle = BG;
  ctx.fillRect(0, 0, W, H);
  const scale = (Math.max(W / avatar.width, H / avatar.height)) * 1.3;
  ctx.globalAlpha = 0.4;
  ctx.filter = 'blur(22px)';
  ctx.drawImage(avatar, (W - avatar.width * scale) / 2, (H - avatar.height * scale) / 2, avatar.width * scale, avatar.height * scale);
  ctx.filter = 'none';
  ctx.globalAlpha = 1;
  const shade = ctx.createLinearGradient(0, 0, W, 0);
  shade.addColorStop(0, 'rgba(0, 0, 0, 0.1)');
  shade.addColorStop(1, 'rgba(0, 0, 0, 0.55)');
  ctx.fillStyle = shade;
  ctx.fillRect(0, 0, W, H);
  ctx.fillStyle = 'rgba(255, 255, 255, 0.05)';
  for (let y = 12; y < H; y += 20) for (let x = 12; x < W; x += 20) ctx.fillRect(x, y, 2, 2);
  return canvas;
}

function chip(ctx, text, x, y, color, tinted) {
  ctx.font = `bold 15px ${FONT}`;
  const w = ctx.measureText(text).width + 30;
  roundRect(ctx, x, y, w, 28, 14, { fill: 'rgba(0, 0, 0, 0.4)' });
  if (tinted) {
    ctx.globalAlpha = 0.22;
    roundRect(ctx, x, y, w, 28, 14, { fill: color });
    ctx.globalAlpha = 1;
  }
  ctx.fillStyle = color;
  ctx.textAlign = 'left';
  ctx.fillText(text, x + 15, y + 19);
}

function hexagon(ctx, x, y, r) {
  ctx.beginPath();
  for (let i = 0; i < 6; i++) {
    const a = (Math.PI / 3) * i - Math.PI / 2;
    ctx.lineTo(x + r * Math.cos(a), y + r * Math.sin(a));
  }
  ctx.closePath();
}

function drawScene(ctx, backdrop, avatar, t) {
  ctx.drawImage(backdrop, 0, 0);
  const lit = t >= BURST;
  const since = Math.max(t - BURST, 0);
  const fill = easeOut(clamp(t / 1.8));
  const xp = Math.round(START_XP + (REQUIRED - START_XP) * fill);

  ctx.save();
  ctx.beginPath();
  ctx.roundRect(0, 0, W, H, 22);
  ctx.clip();

  if (lit) {
    const fade = 1 - clamp((since - 1.4) / 0.9);
    ctx.save();
    ctx.translate(CX, CY);
    ctx.rotate(since * 0.5);
    for (let i = 0; i < 24; i += 2) {
      ctx.rotate(TAU / 12);
      ctx.beginPath();
      ctx.moveTo(0, 0);
      ctx.arc(0, 0, W, 0, TAU / 24);
      ctx.closePath();
      ctx.fillStyle = alpha(0.16 * fade);
      ctx.fill();
    }
    ctx.restore();
    for (const delay of [0, 0.22]) {
      const k = clamp((since - delay) / 0.9);
      if (k > 0 && k < 1) {
        ctx.beginPath();
        ctx.arc(CX, CY, R + 6 + easeOut(k) * 260, 0, TAU);
        ctx.strokeStyle = alpha(0.7 * (1 - k));
        ctx.lineWidth = 6 * (1 - k) + 1;
        ctx.stroke();
      }
    }
  }

  // Avatar, with a glow that pulses after the level up.
  const pulse = lit ? 22 + 16 * Math.sin(since * 7) * (1 - clamp(since / 2.4)) : 14;
  ctx.save();
  ctx.shadowColor = alpha(0.8);
  ctx.shadowBlur = pulse;
  ctx.beginPath();
  ctx.arc(CX, CY, R + 8, 0, TAU);
  ctx.fillStyle = ACCENT;
  ctx.fill();
  ctx.restore();
  ctx.beginPath();
  ctx.arc(CX, CY, R + 4, 0, TAU);
  ctx.fillStyle = BG;
  ctx.fill();
  drawAvatar(ctx, avatar, CX, CY, R);

  ctx.textBaseline = 'alphabetic';
  if (lit) chip(ctx, 'LEVEL UP', LEFT, 32, ACCENT, true);
  else chip(ctx, `NEXT: LEVEL ${LEVEL + 1}`, LEFT, 32, '#b5bac1', false);

  ctx.fillStyle = '#f2f3f5';
  ctx.textAlign = 'left';
  ctx.font = `bold 34px ${FONT}`;
  fitText(ctx, 'disgmetidev', RIGHT - LEFT - 170, { maxSize: 34, minSize: 16, font: ctx.font });
  ctx.fillText('disgmetidev', LEFT, 100);

  ctx.save();
  const pop = lit ? 1 + 0.3 * (1 - easeOut(clamp(since / 0.45))) : 1;
  ctx.translate(RIGHT, 60);
  ctx.scale(pop, pop);
  ctx.textAlign = 'right';
  ctx.fillStyle = lit ? ACCENT : '#80848e';
  ctx.font = `bold 32px ${FONT}`;
  ctx.fillText(`LEVEL ${lit ? LEVEL + 1 : LEVEL}`, 0, 0);
  ctx.restore();

  ctx.save();
  if (lit) {
    ctx.shadowColor = alpha(0.9);
    ctx.shadowBlur = 16 * (1 - clamp(since / 1.8)) + 8;
  }
  progressBar(ctx, LEFT, 122, RIGHT - LEFT, 28, xp / REQUIRED, { background: 'rgba(0, 0, 0, 0.45)', foreground: [ACCENT, '#ffd36e'] });
  ctx.restore();
  ctx.textAlign = 'left';
  ctx.fillStyle = '#b5bac1';
  ctx.font = `20px ${FONT}`;
  ctx.fillText(`${xp} / ${REQUIRED} XP`, LEFT, 184);
  ctx.textAlign = 'right';
  ctx.fillStyle = '#f2f3f5';
  ctx.font = `bold 20px ${FONT}`;
  ctx.fillText(`${Math.round((xp / REQUIRED) * 100)}%`, RIGHT, 184);

  if (lit) {
    const k = clamp(since / 0.55);
    const s = easeBack(k);
    if (k > 0) {
      const bx = CX + R * 0.72;
      const by = CY + R * 0.8;
      ctx.save();
      ctx.translate(bx, by);
      ctx.scale(s, s);
      ctx.shadowColor = alpha(0.9);
      ctx.shadowBlur = 14;
      hexagon(ctx, 0, 0, 32);
      ctx.fillStyle = BG;
      ctx.fill();
      ctx.restore();
      ctx.save();
      ctx.translate(bx, by);
      ctx.scale(s, s);
      hexagon(ctx, 0, 0, 26);
      ctx.fillStyle = ACCENT;
      ctx.fill();
      ctx.fillStyle = BG;
      ctx.textAlign = 'center';
      ctx.font = `bold 24px ${FONT}`;
      ctx.fillText(String(LEVEL + 1), 0, 8);
      ctx.restore();
    }

    for (const p of confetti) {
      if (since > p.life) continue;
      const x = CX + p.vx * since;
      const y = CY + p.vy * since + 0.5 * 760 * since * since;
      ctx.save();
      ctx.translate(x, y);
      ctx.rotate(p.turn + p.spin * since);
      ctx.globalAlpha = clamp((p.life - since) / 0.5) * 0.9;
      ctx.fillStyle = p.color;
      if (p.round) {
        ctx.beginPath();
        ctx.arc(0, 0, p.size / 2, 0, TAU);
        ctx.fill();
      } else {
        ctx.fillRect(-p.size / 2, -p.size / 4, p.size, p.size / 2);
      }
      ctx.restore();
    }

    const flash = 0.4 * (1 - clamp(since / 0.22));
    if (flash > 0) {
      ctx.fillStyle = `rgba(255, 255, 255, ${flash})`;
      ctx.fillRect(0, 0, W, H);
    }
  }
  ctx.restore();
}

async function main() {
  const avatar = await loadAvatar(path.join(__dirname, '..', 'images', 'avatar.png'));
  const backdrop = makeBackdrop(avatar);
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'easelkit-gif-'));
  const frames = Math.round(DURATION * FPS);
  const fadeFrom = DURATION - 0.6;
  for (let i = 0; i < frames; i++) {
    const t = i / FPS;
    const canvas = createCanvas(W, H);
    const ctx = canvas.getContext('2d');
    if (t < fadeFrom) {
      drawScene(ctx, backdrop, avatar, t);
    } else {
      // The last frames dissolve into the first one so the loop has no jump.
      drawScene(ctx, backdrop, avatar, 0);
      const top = createCanvas(W, H);
      drawScene(top.getContext('2d'), backdrop, avatar, t);
      ctx.globalAlpha = 1 - (t - fadeFrom) / 0.6;
      ctx.drawImage(top, 0, 0);
    }
    fs.writeFileSync(path.join(dir, `f${String(i).padStart(3, '0')}.png`), canvas.toBuffer('image/png'));
  }

  const out = path.join(__dirname, '..', 'images', 'discord-level-up.gif');
  const filter = 'split[a][b];[a]palettegen=max_colors=160:reserve_transparent=1:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle:alpha_threshold=128';
  const run = spawnSync('ffmpeg', ['-y', '-loglevel', 'error', '-framerate', String(FPS), '-i', path.join(dir, 'f%03d.png'), '-vf', filter, '-loop', '0', out], { stdio: 'inherit' });
  fs.rmSync(dir, { recursive: true, force: true });
  if (run.error || run.status !== 0) throw new Error('ffmpeg failed; is it installed and on PATH?');
  console.log(`${path.relative(process.cwd(), out)}: ${frames} frames, ${(fs.statSync(out).size / 1024).toFixed(0)} KB`);
}

main().catch((err) => {
  console.error(err.message);
  process.exit(1);
});
