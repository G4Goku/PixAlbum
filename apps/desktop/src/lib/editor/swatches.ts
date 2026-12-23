/**
 * Colours that suit a spread, taken from its photos: median cut over their thumbnails' pixels.
 * Each round splits the box of colours with the widest spread at the median of that channel;
 * a swatch is the average of a box, the busiest first.
 */

export type Rgb = readonly [number, number, number];

function widest(box: readonly Rgb[]): { channel: 0 | 1 | 2; range: number } {
  let best: { channel: 0 | 1 | 2; range: number } = { channel: 0, range: -1 };
  for (const channel of [0, 1, 2] as const) {
    let lo = 255;
    let hi = 0;
    for (const p of box) {
      lo = Math.min(lo, p[channel]);
      hi = Math.max(hi, p[channel]);
    }
    if (hi - lo > best.range) best = { channel, range: hi - lo };
  }
  return best;
}

function average(box: readonly Rgb[]): Rgb {
  const sum = [0, 0, 0];
  for (const p of box) for (const c of [0, 1, 2] as const) sum[c] = (sum[c] ?? 0) + p[c];
  return [0, 1, 2].map((c) => Math.round((sum[c] ?? 0) / box.length)) as unknown as Rgb;
}

/**
 * The cut nearest the median where the channel's value changes, so pixels of one shade stay
 * together (a sorted box with more than one value always has one).
 */
function cutNear(box: readonly Rgb[], channel: 0 | 1 | 2, mid: number): number {
  for (let d = 0; d < box.length; d++) {
    for (const i of [mid - d, mid + d]) {
      if (i > 0 && i < box.length && box[i - 1]?.[channel] !== box[i]?.[channel]) return i;
    }
  }
  return mid;
}

/** Up to `count` colours standing for `pixels`, the most common first. */
export function medianCut(pixels: readonly Rgb[], count: number): Rgb[] {
  if (pixels.length === 0 || count < 1) return [];
  const boxes: Rgb[][] = [[...pixels]];
  while (boxes.length < count) {
    let pick = -1;
    let range = 0;
    boxes.forEach((box, i) => {
      const w = widest(box);
      if (box.length > 1 && w.range > range) {
        pick = i;
        range = w.range;
      }
    });
    if (pick < 0) break;
    const box = boxes[pick] ?? [];
    const { channel } = widest(box);
    box.sort((a, b) => a[channel] - b[channel]);
    const mid = cutNear(box, channel, Math.floor(box.length / 2));
    boxes.splice(pick, 1, box.slice(0, mid), box.slice(mid));
  }
  return boxes.sort((a, b) => b.length - a.length).map(average);
}

export function toHex([r, g, b]: Rgb): string {
  return `#${[r, g, b].map((c) => c.toString(16).padStart(2, "0")).join("")}`.toUpperCase();
}
