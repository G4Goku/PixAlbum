/**
 * Structural similarity of two RGBA images of the same size. Mirrors
 * `crates/album-render/src/ssim.rs`: 8 × 8 windows every 4 px on each of R, G, B; the result is
 * the lowest of the three channel means (1 = identical).
 */

const WINDOW = 8;
const STEP = 4;
const C1 = (0.01 * 255) ** 2;
const C2 = (0.03 * 255) ** 2;

export function ssim(a: Uint8Array, b: Uint8Array, width: number, height: number): number {
  if (a.length !== width * height * 4 || b.length !== a.length)
    throw new Error("image sizes differ");
  if (width < WINDOW || height < WINDOW) return a.every((v, i) => v === b[i]) ? 1 : 0;
  let lowest = 1;
  for (let channel = 0; channel < 3; channel++) {
    lowest = Math.min(lowest, channelSsim(a, b, width, height, channel));
  }
  return lowest;
}

function channelSsim(
  a: Uint8Array,
  b: Uint8Array,
  width: number,
  height: number,
  channel: number,
): number {
  const n = WINDOW * WINDOW;
  let total = 0;
  let windows = 0;
  for (let y0 = 0; y0 + WINDOW <= height; y0 += STEP) {
    for (let x0 = 0; x0 + WINDOW <= width; x0 += STEP) {
      let sa = 0;
      let sb = 0;
      let saa = 0;
      let sbb = 0;
      let sab = 0;
      for (let y = y0; y < y0 + WINDOW; y++) {
        for (let x = x0; x < x0 + WINDOW; x++) {
          const i = (y * width + x) * 4 + channel;
          const va = a[i] ?? 0;
          const vb = b[i] ?? 0;
          sa += va;
          sb += vb;
          saa += va * va;
          sbb += vb * vb;
          sab += va * vb;
        }
      }
      const ma = sa / n;
      const mb = sb / n;
      const va = saa / n - ma * ma;
      const vb = sbb / n - mb * mb;
      const cov = sab / n - ma * mb;
      total += ((2 * ma * mb + C1) * (2 * cov + C2)) / ((ma * ma + mb * mb + C1) * (va + vb + C2));
      windows++;
    }
  }
  return total / windows;
}
