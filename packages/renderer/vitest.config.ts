import { defineConfig } from "vitest/config";

// The parity test loads CanvasKit's wasm (a few seconds on a cold start).
export default defineConfig({
  test: { environment: "node", testTimeout: 30_000 },
});
