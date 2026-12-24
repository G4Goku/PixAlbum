/**
 * Photos for the editor canvas as GPU textures: decoded off the main thread from the app's
 * cached previews, resized to the size the screen needs, and kept within a memory budget
 * (least recently drawn first out).
 */

import type { CanvasKit, Image } from "canvaskit-wasm";
import { pxaUrl } from "../pxa";
import { type Level, levelFor } from "./needs";

interface Entry {
  image: Image;
  bitmap: ImageBitmap;
  bytes: number;
  used: number;
  /** A newer preview exists: shown until it is loaded. */
  stale: boolean;
}

/** Texture memory the editor keeps, in bytes. */
const BUDGET = 300 * 1024 * 1024;

let inFlight = 0;

/** Photos being fetched and decoded for the canvas right now (the canvas bench waits for 0). */
export function imagesLoading(): number {
  return inFlight;
}

export class ImageCache {
  private readonly entries = new Map<number, Map<Level, Entry>>();
  private readonly loading = new Set<string>();
  private readonly failed = new Set<string>();
  private bytes = 0;
  private tick = 0;
  private disposed = false;

  constructor(
    private readonly ck: CanvasKit,
    /** Called when an image arrives, so the canvas draws again. */
    private readonly changed: () => void,
  ) {}

  /** Starts a frame: asks for every photo at the size it is drawn (long edge, device px). */
  prepare(needs: ReadonlyMap<number, number>): void {
    this.tick++;
    for (const [id, px] of needs) {
      const level = levelFor(px);
      const entry = this.entries.get(id)?.get(level);
      if (!entry || entry.stale) void this.load(id, level);
    }
  }

  /** The sharpest image loaded for the photo, or null while none is. */
  best(id: number): Image | null {
    const levels = this.entries.get(id);
    if (!levels) return null;
    let best: Entry | undefined;
    let bestLevel = 0;
    for (const [level, entry] of levels) {
      if (level > bestLevel) {
        best = entry;
        bestLevel = level;
      }
    }
    if (!best) return null;
    best.used = this.tick;
    return best.image;
  }

  /**
   * Previews were made for these photos: load them again, showing the old ones meanwhile. A
   * photo that failed to load (no preview yet, nothing to stand in) is asked for again too.
   */
  refresh(ids: readonly number[]): void {
    let any = false;
    for (const id of ids) {
      for (const entry of this.entries.get(id)?.values() ?? []) entry.stale = true;
      for (const key of [...this.failed]) {
        if (key.startsWith(`${id}:`)) any = this.failed.delete(key) || any;
      }
      any ||= this.entries.has(id);
    }
    if (any) this.changed();
  }

  dispose(): void {
    this.disposed = true;
    for (const [id, levels] of this.entries) {
      for (const level of [...levels.keys()]) this.drop(id, level);
    }
  }

  private async load(id: number, level: Level): Promise<void> {
    const key = `${id}:${level}`;
    if (this.loading.has(key) || this.failed.has(key)) return;
    this.loading.add(key);
    inFlight++;
    try {
      const response = await fetch(pxaUrl(level === 256 ? "t" : "p", id));
      if (!response.ok) throw new Error(`HTTP ${response.status}`);
      let bitmap = await createImageBitmap(await response.blob());
      const long = Math.max(bitmap.width, bitmap.height);
      if (long > level) {
        const s = level / long;
        const smaller = await createImageBitmap(bitmap, {
          resizeWidth: Math.max(1, Math.round(bitmap.width * s)),
          resizeHeight: Math.max(1, Math.round(bitmap.height * s)),
          resizeQuality: "high",
        });
        bitmap.close();
        bitmap = smaller;
      }
      if (this.disposed) {
        bitmap.close();
        return;
      }
      const image = this.ck.MakeLazyImageFromTextureSource(bitmap);
      this.drop(id, level); // the stale image this one replaces
      let levels = this.entries.get(id);
      if (!levels) {
        levels = new Map();
        this.entries.set(id, levels);
      }
      const bytes = bitmap.width * bitmap.height * 4;
      levels.set(level, { image, bitmap, bytes, used: this.tick, stale: false });
      this.bytes += bytes;
      this.evict();
      this.changed();
    } catch {
      this.failed.add(key);
    } finally {
      this.loading.delete(key);
      inFlight--;
    }
  }

  /** Frees the least recently drawn images until the cache fits its budget. */
  private evict(): void {
    while (this.bytes > BUDGET) {
      let oldest: [number, Level, number] | null = null;
      for (const [id, levels] of this.entries) {
        for (const [level, entry] of levels) {
          if (entry.used < this.tick && (!oldest || entry.used < oldest[2])) {
            oldest = [id, level, entry.used];
          }
        }
      }
      if (!oldest) return;
      this.drop(oldest[0], oldest[1]);
    }
  }

  private drop(id: number, level: Level): void {
    const levels = this.entries.get(id);
    const entry = levels?.get(level);
    if (!levels || !entry) return;
    entry.image.delete();
    entry.bitmap.close();
    this.bytes -= entry.bytes;
    levels.delete(level);
    if (levels.size === 0) this.entries.delete(id);
  }
}
