// Measures how smoothly the photo grid scrolls: scrolls it at a steady speed and times every frame.

/** A frame slower than this missed at least one 60 Hz refresh (16.7 ms), allowing for jitter. */
export const LATE_MS = 25;
/** A quick flick through a shoot, in pixels per second. */
export const SCROLL_SPEED = 3000;
const MAX_MS = 8000;
/** Lets the palette close before the first frame is timed. */
const SETTLE_MS = 300;

export interface FrameStats {
  frames: number;
  /** Frames per second on average. */
  fps: number;
  /** Frame times in milliseconds: median, 95th percentile and slowest. */
  p50: number;
  p95: number;
  max: number;
  /** Frames slower than [`LATE_MS`]. */
  late: number;
}

const percentile = (sorted: readonly number[], p: number) =>
  sorted[Math.min(sorted.length - 1, Math.max(0, Math.ceil(p * sorted.length) - 1))] ?? 0;

/** Sums up frame intervals (milliseconds between animation frames). */
export function frameStats(intervals: readonly number[]): FrameStats {
  const sorted = [...intervals].sort((a, b) => a - b);
  const total = sorted.reduce((sum, ms) => sum + ms, 0);
  return {
    frames: sorted.length,
    fps: total > 0 ? Math.round((sorted.length * 1000) / total) : 0,
    p50: Math.round(percentile(sorted, 0.5)),
    p95: Math.round(percentile(sorted, 0.95)),
    max: Math.round(sorted[sorted.length - 1] ?? 0),
    late: sorted.filter((ms) => ms > LATE_MS).length,
  };
}

/** One line for the person who asked. */
export function describeFrames(s: FrameStats): string {
  if (s.frames === 0) return "Grid scrolling: nothing to scroll.";
  return `Grid scrolling: ${s.fps} fps on average; 95% of frames within ${s.p95} ms, slowest ${s.max} ms; ${s.late} of ${s.frames} frames late.`;
}

/**
 * Scrolls `el` from the top towards the bottom at [`SCROLL_SPEED`] for up to 8 s, then puts it
 * back where it was. Resolves with the time between each pair of animation frames, and how far
 * it scrolled.
 */
export function measureScroll(el: HTMLElement): Promise<{ intervals: number[]; px: number }> {
  const before = el.scrollTop;
  const end = Math.max(0, el.scrollHeight - el.clientHeight);
  const intervals: number[] = [];
  el.scrollTop = 0;
  return new Promise((resolve) => {
    let start: number | null = null;
    let prev = 0;
    const step = (t: number) => {
      if (start === null) start = t;
      else intervals.push(t - prev);
      prev = t;
      const elapsed = t - start;
      const top = Math.min(end, (elapsed * SCROLL_SPEED) / 1000);
      el.scrollTop = top;
      if (top >= end || elapsed >= MAX_MS) {
        el.scrollTop = before;
        resolve({ intervals, px: Math.round(top) });
      } else {
        requestAnimationFrame(step);
      }
    };
    requestAnimationFrame(step);
  });
}

/**
 * Measures the photo grid on screen. `say` gets the one-line result; `log` gets the details,
 * with `context` (such as the photo count and cell size) at the end.
 */
export async function measureGrid(
  say: (text: string) => void,
  log: (line: string) => void,
  context: string,
): Promise<void> {
  await new Promise((r) => setTimeout(r, SETTLE_MS));
  const el = document.querySelector<HTMLElement>('[role="listbox"][aria-label="Photos"]');
  if (!el) {
    say("Show the grid to measure scrolling.");
    return;
  }
  const { intervals, px } = await measureScroll(el);
  const s = frameStats(intervals);
  say(describeFrames(s));
  log(
    `grid scroll: ${s.fps} fps, p50 ${s.p50} ms, p95 ${s.p95} ms, max ${s.max} ms, late ${s.late}/${s.frames}, ${px} px at ${SCROLL_SPEED} px/s, ${context}`,
  );
}
