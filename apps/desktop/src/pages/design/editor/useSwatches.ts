import type { Spread_Serialize as Spread } from "@pixalbum/bindings";
import { useEffect, useState } from "react";
import { medianCut, type Rgb, toHex } from "../../../lib/editor/swatches";
import { pxaUrl } from "../../../lib/pxa";

/** Swatches per spread photo set; thumbnails sampled at this size. */
const COUNT = 6;
const SAMPLE = 32;
/** Photos sampled at most, so a full spread stays quick. */
const MAX_PHOTOS = 12;

const cache = new Map<string, Promise<string[]>>();

/** The photos on a spread: in frames and behind it. */
function photoIds(spread: Spread | undefined): number[] {
  if (!spread) return [];
  const ids = new Set<number>();
  for (const e of spread.elements) if (e.kind === "photo" && e.photo) ids.add(e.photo.id);
  if (spread.background.kind === "image") ids.add(spread.background.photo.id);
  return [...ids].sort((a, b) => a - b).slice(0, MAX_PHOTOS);
}

async function sample(id: number): Promise<Rgb[]> {
  try {
    const response = await fetch(pxaUrl("t", id));
    if (!response.ok) return [];
    const bitmap = await createImageBitmap(await response.blob(), {
      resizeWidth: SAMPLE,
      resizeHeight: SAMPLE,
      resizeQuality: "medium",
    });
    const canvas = new OffscreenCanvas(SAMPLE, SAMPLE);
    const g = canvas.getContext("2d");
    g?.drawImage(bitmap, 0, 0);
    bitmap.close();
    const data = g?.getImageData(0, 0, SAMPLE, SAMPLE).data;
    const pixels: Rgb[] = [];
    if (data) {
      for (let i = 0; i < data.length; i += 4) {
        pixels.push([data[i] ?? 0, data[i + 1] ?? 0, data[i + 2] ?? 0]);
      }
    }
    return pixels;
  } catch {
    return [];
  }
}

/** Six colours from the spread's photos (none while they load, or with no photos). */
export function useSwatches(spread: Spread | undefined): string[] {
  const key = photoIds(spread).join(",");
  const [swatches, setSwatches] = useState<string[]>([]);
  useEffect(() => {
    if (!key) {
      setSwatches([]);
      return;
    }
    let live = true;
    let pending = cache.get(key);
    if (!pending) {
      pending = Promise.all(key.split(",").map((id) => sample(Number(id)))).then((all) =>
        medianCut(all.flat(), COUNT).map(toHex),
      );
      cache.set(key, pending);
    }
    void pending.then((s) => live && setSwatches(s));
    return () => {
      live = false;
    };
  }, [key]);
  return swatches;
}
