/**
 * Spread thumbnails for the editor's strip, drawn by the same renderer as the canvas but on the
 * CPU, from the photos' grid thumbnails. Each is drawn into its own 2D canvas.
 */

import type { Album_Serialize as Album } from "@pixalbum/bindings";
import { drawSpread, spreadBox } from "@pixalbum/renderer";
import type { CanvasKit, Image } from "canvaskit-wasm";
import { pxaUrl } from "../pxa";
import { fontSet, loadFonts, pendingFonts, textFiles } from "./fonts";
import { frameLooks, loadLooks, lookImages, pendingLooks } from "./looks";

/** Frames whose photo has not arrived yet, and frames with no photo (as on the canvas). */
const PENDING_FILL = "#3A3A3A";
const EMPTY_FILL = "#D9D6D0";

export class Thumbs {
  private readonly photos = new Map<number, Image>();
  private readonly loading = new Map<number, Promise<void>>();
  private readonly failed = new Set<number>();
  private disposed = false;

  constructor(private readonly ck: CanvasKit) {}

  /**
   * Draws the trim box of spread `index` into `target`, `h` device pixels tall. Returns what
   * it is still waiting for (photos, fonts, looks): draw again once that settles.
   */
  draw(album: Album, index: number, target: HTMLCanvasElement, h: number): Promise<void> | null {
    const { ck } = this;
    if (this.disposed) return null;
    const elements = album.spreads[index]?.elements ?? [];
    const fonts = pendingFonts(ck, textFiles(elements));
    const looks = pendingLooks(ck, frameLooks(elements));
    const box = spreadBox(album.preset);
    const scale = h / box.h;
    const w = Math.max(1, Math.round(box.w * scale));
    const surface = ck.MakeSurface(w, h);
    if (!surface) return null;
    const missing: number[] = [];
    try {
      const canvas = surface.getCanvas();
      canvas.clear(ck.WHITE);
      canvas.translate(-box.bleed * scale, -box.bleed * scale);
      const image = (id: number) => {
        const photo = this.photos.get(id);
        if (!photo && !this.failed.has(id)) missing.push(id);
        return photo ?? null;
      };
      drawSpread(ck, canvas, album, index, scale, image, {
        pendingFill: PENDING_FILL,
        emptyFill: EMPTY_FILL,
        fonts: fontSet(ck),
        looks: lookImages(ck),
      });
      const pixels = canvas.readPixels(0, 0, {
        width: w,
        height: h,
        colorType: ck.ColorType.RGBA_8888,
        alphaType: ck.AlphaType.Unpremul,
        colorSpace: ck.ColorSpace.SRGB,
      });
      if (pixels instanceof Uint8Array) {
        if (target.width !== w) target.width = w;
        if (target.height !== h) target.height = h;
        const data = new Uint8ClampedArray(pixels);
        target.getContext("2d")?.putImageData(new ImageData(data, w, h), 0, 0);
      }
    } finally {
      surface.delete();
    }
    if (missing.length === 0 && fonts.length === 0 && looks.length === 0) return null;
    const waits = [this.load(missing), loadFonts(ck, fonts), loadLooks(ck, looks)];
    return Promise.all(waits).then(() => {});
  }

  /** Loads photos for `draw`; resolves when each has arrived or failed. */
  async load(ids: readonly number[]): Promise<void> {
    await Promise.all(ids.map((id) => this.loadOne(id)));
  }

  /** Previews were made for these photos: forget the stand-ins. True if any was held. */
  refresh(ids: readonly number[]): boolean {
    let any = false;
    for (const id of ids) {
      const photo = this.photos.get(id);
      if (photo) {
        photo.delete();
        this.photos.delete(id);
        any = true;
      }
      any = this.failed.delete(id) || any;
    }
    return any;
  }

  dispose(): void {
    this.disposed = true;
    for (const photo of this.photos.values()) photo.delete();
    this.photos.clear();
  }

  private loadOne(id: number): Promise<void> {
    let pending = this.loading.get(id);
    if (pending) return pending;
    pending = (async () => {
      try {
        const response = await fetch(pxaUrl("t", id));
        if (!response.ok) throw new Error(`HTTP ${response.status}`);
        const bytes = new Uint8Array(await response.arrayBuffer());
        if (this.disposed) return;
        const photo = this.ck.MakeImageFromEncoded(bytes);
        if (!photo) throw new Error("not an image");
        this.photos.get(id)?.delete();
        this.photos.set(id, photo);
      } catch {
        this.failed.add(id);
      } finally {
        this.loading.delete(id);
      }
    })();
    this.loading.set(id, pending);
    return pending;
  }
}
