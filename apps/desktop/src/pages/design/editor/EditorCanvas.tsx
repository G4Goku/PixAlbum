import { type Album_Serialize as Album, events } from "@pixalbum/bindings";
import { drawSpread, spreadBox } from "@pixalbum/renderer";
import type { CanvasKit, GrDirectContext, Surface } from "canvaskit-wasm";
import { useEffect, useRef } from "react";
import { inApp } from "../../../lib/app";
import { fontSet, loadFonts, pendingFonts, textFiles } from "../../../lib/editor/fonts";
import { ImageCache } from "../../../lib/editor/imageCache";
import { frameLooks, loadLooks, lookImages, pendingLooks } from "../../../lib/editor/looks";
import { photoNeeds } from "../../../lib/editor/needs";
import type { View } from "../../../lib/editor/viewport";
import { useFonts } from "../../../store/fonts";

/** Around the spread (theme `panel`). */
const PASTEBOARD = [0x1e / 255, 0x1e / 255, 0x1e / 255, 1] as const;
/** Frames whose photo is still loading, and frames with no photo yet. */
const PENDING_FILL = "#3A3A3A";
const EMPTY_FILL = "#D9D6D0";
/** How strongly a design's sample words show: they are there to type over, and never print. */
const SAMPLES = 0.5;

interface Props {
  ck: CanvasKit;
  album: Album;
  index: number;
  view: View;
  /** Canvas size in CSS pixels, and device pixels per CSS pixel. */
  size: { w: number; h: number };
  dpr: number;
  /** A text box being edited over the canvas, left out of the picture. */
  hide?: number | null;
  /** WebGL is missing or was lost; the parent shows a message or mounts a new canvas. */
  onFailed: (lost: boolean) => void;
}

interface Gpu {
  context: GrDirectContext;
  surface: Surface | null;
  cache: ImageCache;
}

/**
 * The spread on a WebGL canvas, drawn by `@pixalbum/renderer` (the same steps as export). It
 * draws only when something changed, at most once a frame; photos come from `ImageCache` at
 * the size the zoom needs.
 */
export function EditorCanvas({ ck, album, index, view, size, dpr, hide, onFailed }: Props) {
  const ref = useRef<HTMLCanvasElement>(null);
  const fonts = useFonts((s) => s.version);
  const gpu = useRef<Gpu | null>(null);
  const frame = useRef(0);
  const latest = useRef({ album, index, view, size, dpr, hide });
  latest.current = { album, index, view, size, dpr, hide };
  const failed = useRef(onFailed);
  failed.current = onFailed;

  const draw = useRef(() => {
    frame.current = 0;
    const g = gpu.current;
    const canvas = ref.current;
    if (!g || !canvas) return;
    const { album, index, view, size, dpr, hide } = latest.current;
    const spread = album.spreads[index];
    const w = Math.round(size.w * dpr);
    const h = Math.round(size.h * dpr);
    if (!spread || w <= 0 || h <= 0) return;
    if (!g.surface || canvas.width !== w || canvas.height !== h) {
      g.surface?.delete();
      canvas.width = w;
      canvas.height = h;
      g.surface = ck.MakeOnScreenGLSurface(g.context, w, h, ck.ColorSpace.SRGB);
      if (!g.surface) return;
    }
    const box = spreadBox(album.preset);
    g.cache.prepare(photoNeeds(spread, box, view.zoom * dpr));
    const fonts = pendingFonts(ck, textFiles(spread.elements));
    if (fonts.length > 0) void loadFonts(ck, fonts).then((any) => any && request());
    const looks = pendingLooks(ck, frameLooks(spread.elements));
    if (looks.length > 0) void loadLooks(ck, looks).then((any) => any && request());
    const c = g.surface.getCanvas();
    c.clear(ck.Color4f(...PASTEBOARD));
    c.save();
    c.scale(dpr, dpr);
    c.translate(view.x - box.bleed * view.zoom, view.y - box.bleed * view.zoom);
    drawSpread(ck, c, album, index, view.zoom, (id) => g.cache.best(id), {
      pendingFill: PENDING_FILL,
      emptyFill: EMPTY_FILL,
      samples: SAMPLES,
      fonts: fontSet(ck),
      looks: lookImages(ck),
      hide: hide ?? undefined,
    });
    c.restore();
    g.surface.flush();
  }).current;

  const request = useRef(() => {
    if (!frame.current) frame.current = requestAnimationFrame(draw);
  }).current;

  useEffect(() => {
    const canvas = ref.current;
    if (!canvas) return;
    const handle = ck.GetWebGLContext(canvas);
    const context = handle ? ck.MakeWebGLContext(handle) : null;
    if (!context) {
      failed.current(false);
      return;
    }
    const cache = new ImageCache(ck, request);
    gpu.current = { context, surface: null, cache };
    const lost = (e: Event) => {
      e.preventDefault();
      failed.current(true);
    };
    canvas.addEventListener("webglcontextlost", lost);
    const unlisten = inApp
      ? events.previewsReadyEvent.listen((e) => cache.refresh(e.payload.ids))
      : null;
    request();
    return () => {
      cancelAnimationFrame(frame.current);
      frame.current = 0;
      canvas.removeEventListener("webglcontextlost", lost);
      void unlisten?.then((stop) => stop());
      cache.dispose();
      gpu.current?.surface?.delete();
      context.delete();
      gpu.current = null;
    };
  }, [ck, request]);

  // biome-ignore lint/correctness/useExhaustiveDependencies: draws again whenever any input changes
  useEffect(request, [album, index, view, size, dpr, hide, fonts, request]);

  return (
    <canvas ref={ref} role="img" aria-label="The spread" className="absolute inset-0 size-full" />
  );
}
