// Draws web-article-header.gif with easelkit-web. All names and numbers are sample values.
// Run: node docs/examples/web/article-header.mjs
import { USER, page, rect, text, icon, logo, createCanvas, saveGif } from './common.mjs';

const HEADLINE = ['I wanted the same pixels', 'on my server', 'and in my page.'];

/** `time` is in seconds. The headline is typed out, then the byline appears. */
function articleHeader(createCanvas, avatar, time = Infinity) {
  const ink = '#1f1e1b';
  const soft = '#6d6a62';
  const { canvas, ctx } = page(createCanvas, 1000, 525, '#f1eee6');
  logo(ctx, 64, 52, 38, ink);
  text(ctx, 'NOTES ON RENDERING', 114, 80, 17, soft, { bold: true });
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
    icon(ctx, 'clock', 808, 440, 20, soft);
    text(ctx, '6 min read', 936, 456, 17, soft, { align: 'right' });
  }
  return canvas;
}

await saveGif('article-header', articleHeader, { fps: 12, seconds: 7 });
