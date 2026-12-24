import type { CanvasKit } from "canvaskit-wasm";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ImageCache, imagesLoading } from "./imageCache";

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("ImageCache", () => {
  it("asks again for a photo that failed once its preview is made", async () => {
    const fetch = vi.fn(async () => new Response(null, { status: 404 }));
    vi.stubGlobal("fetch", fetch);
    const changed = vi.fn();
    const cache = new ImageCache({} as CanvasKit, changed);
    const needs = new Map([[7, 400]]);

    cache.prepare(needs);
    await vi.waitFor(() => expect(imagesLoading()).toBe(0));
    cache.prepare(needs);
    expect(fetch).toHaveBeenCalledTimes(1); // a failed photo is not fetched every frame
    expect(changed).not.toHaveBeenCalled();

    cache.refresh([7]);
    expect(changed).toHaveBeenCalledTimes(1); // the canvas draws again and asks for it
    cache.prepare(needs);
    expect(fetch).toHaveBeenCalledTimes(2);
    await vi.waitFor(() => expect(imagesLoading()).toBe(0));
  });

  it("leaves the canvas alone for photos it never drew", () => {
    const changed = vi.fn();
    const cache = new ImageCache({} as CanvasKit, changed);
    cache.refresh([3, 4]);
    expect(changed).not.toHaveBeenCalled();
  });
});
