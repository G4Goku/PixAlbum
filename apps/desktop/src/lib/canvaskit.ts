/** CanvasKit (Skia in WebAssembly) for the editor, loaded once on first use. */

import CanvasKitInit, { type CanvasKit } from "canvaskit-wasm";
import wasmUrl from "canvaskit-wasm/bin/canvaskit.wasm?url";

let loading: Promise<CanvasKit> | null = null;

export function loadCanvasKit(): Promise<CanvasKit> {
  loading ??= CanvasKitInit({ locateFile: () => wasmUrl }).catch((err: unknown) => {
    loading = null;
    throw err;
  });
  return loading;
}
