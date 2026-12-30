// Copies the `pixalbum` skill to where Claude Code finds it for every project.
// Source of truth: skills/pixalbum. Files that are no longer in the source are removed there.
import { cpSync, existsSync, rmSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const from = fileURLToPath(new URL("../skills/pixalbum", import.meta.url));
const to = join(homedir(), ".claude", "skills", "pixalbum");
if (!existsSync(join(from, "SKILL.md"))) throw new Error(`No skill in ${from}`);
rmSync(to, { recursive: true, force: true });
cpSync(from, to, { recursive: true });
console.log(`skills/pixalbum → ${to}`);
