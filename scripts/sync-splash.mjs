// Copies the generated loading screen into the desktop app.
// Source of truth: brand/src/generate.mjs → brand/splash/splash.html
import { copyFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
copyFileSync(`${root}brand/splash/splash.html`, `${root}apps/desktop/public/splash.html`);
console.log("splash.html → apps/desktop/public/");
