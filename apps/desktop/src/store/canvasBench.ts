/**
 * The canvas bench: drags 30 photos around the open spread for 3 s at fit and 3 s at 200 % and
 * times every frame. The photos it adds live only in the editor's preview; nothing is saved.
 */

import { benchOffset, benchScene } from "../lib/editor/benchScene";
import { dragMove, type MoveDrag } from "../lib/editor/drag";
import { elementBox, union } from "../lib/editor/geometry";
import { spreadGuides } from "../lib/editor/guides";
import { imagesLoading } from "../lib/editor/imageCache";
import { elementTargets, joinTargets, pageTargets, SNAP_PX } from "../lib/editor/snap";
import { ACTUAL_SIZE, zoomPercent } from "../lib/editor/viewport";
import { type FrameStats, frameStats } from "../lib/scrollBench";
import { useAlbum } from "./album";
import { currentView, useEditor, zoomTo } from "./editor";
import { openSpread, useElements } from "./elements";
import { usePhotoList } from "./photoList";

const RUN_MS = 3000;
/** Lets the palette close, and the canvas settle once its photos are in. */
const SETTLE_MS = 300;
/** The longest wait for photos to load before a run starts anyway. */
const LOAD_MS = 8000;
/** The bench's frames keep clear of the trim edge by this much, in mm. */
const INSET_MM = 5;
/** Input the bench holds back while it runs; Esc stops it. */
const BLOCKED = ["keydown", "pointerdown", "pointerup", "pointermove", "wheel", "dblclick"];

let running = false;
let stopped = false;

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
const nextFrame = () => new Promise<number>((r) => requestAnimationFrame(r));

/** Keeps clicks, keys and the wheel away from the canvas while the bench runs. */
function holdInput(): () => void {
  const hold = (e: Event) => {
    if (e instanceof KeyboardEvent && e.key === "Escape") stopped = true;
    e.preventDefault();
    e.stopPropagation();
  };
  for (const type of BLOCKED)
    window.addEventListener(type, hold, { capture: true, passive: false });
  return () => {
    for (const type of BLOCKED) window.removeEventListener(type, hold, { capture: true });
  };
}

/** Waits until the canvas has drawn and every photo it asked for is loaded. */
async function settle(): Promise<void> {
  await nextFrame();
  await nextFrame();
  const until = performance.now() + LOAD_MS;
  while (imagesLoading() > 0 && performance.now() < until && !stopped) await sleep(50);
  await sleep(SETTLE_MS);
}

/** Drags the scene along the bench's path for `ms`; resolves with the frame intervals. */
function dragFor(g: MoveDrag, ms: number, spreadId: number): Promise<number[]> {
  const intervals: number[] = [];
  const zoom = currentView()?.view.zoom ?? 1;
  return new Promise((resolve) => {
    let start: number | null = null;
    let prev = 0;
    const step = (t: number) => {
      if (start === null) start = t;
      else intervals.push(t - prev);
      prev = t;
      const elapsed = t - start;
      if (elapsed >= ms || stopped || useEditor.getState().spreadId !== spreadId) {
        resolve(intervals);
        return;
      }
      const { dx, dy } = benchOffset(elapsed);
      const { elements, lines } = dragMove(g, dx, dy, SNAP_PX / zoom, {
        snap: true,
        straight: false,
      });
      useElements.getState().setPreview(elements);
      useElements.getState().show({ lines });
      requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  });
}

interface Run {
  /** "fit (45%)" or "200%". */
  zoom: string;
  stats: FrameStats;
}

/**
 * Runs the bench on the open spread. `say` gets the one-line result; `log` gets a line for each
 * zoom, with the scene and canvas size.
 */
export async function measureCanvas(
  say: (text: string) => void,
  log: (line: string) => void,
): Promise<void> {
  const album = useAlbum.getState().view?.album;
  const spread = openSpread();
  if (running || !album || !spread) return;
  const scene = benchScene(
    spread.elements,
    usePhotoList.getState().ids,
    (() => {
      const { trim } = spreadGuides(album.preset);
      return {
        l: trim.x + INSET_MM,
        t: trim.y + INSET_MM,
        r: trim.x + trim.w - INSET_MM,
        b: trim.y + trim.h - INSET_MM,
      };
    })(),
  );
  const moving = scene.filter((e) => !e.locked && !e.hidden);
  const box = union(moving.map(elementBox));
  if (!box) {
    say("Import photos first: the canvas bench drags 30 of them.");
    return;
  }
  running = true;
  stopped = false;
  const before = { view: useEditor.getState().view, selection: useElements.getState().selection };
  const release = holdInput();
  const runs: Run[] = [];
  try {
    say("Measuring canvas dragging… (Esc stops)");
    await sleep(SETTLE_MS);
    const ids = new Set(moving.map((e) => e.id));
    const g: MoveDrag = {
      base: scene,
      ids,
      box,
      targets: joinTargets(pageTargets(spreadGuides(album.preset)), elementTargets(scene, ids)),
    };
    useElements.getState().select([...ids]);
    useElements.getState().setPreview(scene);
    for (const zoom of [null, 2 * ACTUAL_SIZE]) {
      if (zoom === null) useEditor.getState().setView(null);
      else zoomTo(zoom);
      await settle();
      if (stopped) break;
      const intervals = await dragFor(g, RUN_MS, spread.id);
      if (stopped) break;
      const pct = `${zoomPercent(currentView()?.view.zoom ?? 0)}%`;
      runs.push({ zoom: zoom === null ? `fit (${pct})` : pct, stats: frameStats(intervals) });
    }
  } finally {
    useElements.getState().setPreview(null);
    useElements.getState().show({ lines: [] });
    useElements.getState().select(before.selection);
    useEditor.getState().setView(before.view);
    release();
    running = false;
  }
  if (runs.length < 2) {
    say("Stopped measuring the canvas.");
    return;
  }
  const photos = scene.filter((e) => e.kind === "photo" && e.photo !== null).length;
  const { size } = useEditor.getState();
  const context = `${photos} photos, ${scene.length} elements, spread ${album.spreads.findIndex((s) => s.id === spread.id) + 1} of ${album.spreads.length}, canvas ${size.w}×${size.h} px at ${window.devicePixelRatio}x`;
  for (const { zoom, stats: s } of runs) {
    log(
      `canvas drag at ${zoom}: ${s.fps} fps, p50 ${s.p50} ms, p95 ${s.p95} ms, max ${s.max} ms, late ${s.late}/${s.frames}, ${context}`,
    );
  }
  say(describeCanvas(photos, runs));
}

function describeCanvas(photos: number, runs: readonly Run[]): string {
  const parts = runs.map(
    ({ zoom, stats: s }) => `at ${zoom} ${s.fps} fps, 95% of frames within ${s.p95} ms`,
  );
  const late = runs.reduce((n, r) => n + r.stats.late, 0);
  const frames = runs.reduce((n, r) => n + r.stats.frames, 0);
  return `Dragging ${photos} photos: ${parts.join("; ")}; ${late} of ${frames} frames late.`;
}
