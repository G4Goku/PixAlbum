/**
 * Ornaments (`assets/ornaments/ornaments.json`), drawn as album-render `ornament.rs` draws them:
 * art fitted to its box keeping its proportions, centred; a strip's tile repeated along the box's
 * width, stretched to end exactly. The path data (absolute M, L, C, Z) is read the same way in
 * both, into one path filled non-zero.
 */

import type { Foil } from "@pixalbum/bindings";
import type { Path } from "canvaskit-wasm";
import catalogJson from "../../../assets/ornaments/ornaments.json";
import type { Keeper } from "./mask";

export type OrnamentPack = "mandala" | "floral" | "film";
export type OrnamentKind = "art" | "strip";

export interface Ornament {
  /** Kebab-case, kept in album files. */
  id: string;
  name: string;
  pack: OrnamentPack;
  kind: OrnamentKind;
  /** The art's own box `[w, h]`; for a strip, one tile. */
  view: [number, number];
  /** SVG path data in the view's coordinates, filled non-zero. */
  d: string;
}

export interface OrnamentCatalog {
  /** Each foil's dark, mid and light colour. */
  foils: Record<Foil, [string, string, string]>;
  ornaments: Ornament[];
}

export const ORNAMENTS = catalogJson as OrnamentCatalog;

const byId = new Map(ORNAMENTS.ornaments.map((o) => [o.id, o]));

export const ornament = (id: string | null | undefined): Ornament | undefined =>
  id ? byId.get(id) : undefined;

/** A path command with absolute coordinates: M x y, L x y, C x1 y1 x2 y2 x y, Z. */
export type Cmd =
  | ["M", number, number]
  | ["L", number, number]
  | ["C", number, number, number, number, number, number]
  | ["Z"];

const ARITY: Record<string, number> = { M: 2, L: 2, C: 6, Z: 0 };

/** Reads path data of M, L, C and Z with space-separated numbers; anything else ends it. */
export function parse(d: string): Cmd[] {
  const words = d
    .replace(/([A-Za-z])/g, " $1 ")
    .trim()
    .split(/\s+/);
  const out: Cmd[] = [];
  let i = 0;
  while (i < words.length) {
    const letter = words[i++] ?? "";
    const n = ARITY[letter];
    if (n === undefined) break;
    const nums = words.slice(i, i + n).map(Number);
    if (nums.length < n || nums.some((v) => !Number.isFinite(v))) break;
    i += n;
    out.push([letter, ...nums] as Cmd);
  }
  return out;
}

/** How many tiles a strip `w` long and `h` high draws (album-doc `strip_tiles`). */
export function stripTiles(view: [number, number], w: number, h: number): number {
  const tile = (view[0] * h) / view[1];
  if (!Number.isFinite(tile) || tile <= 0 || !Number.isFinite(w)) return 1;
  return Math.min(Math.max(Math.round(w / tile), 1), 2000);
}

/** Where the view maps into a `w × h` box: per copy, [scale x, scale y, offset x, offset y]. */
export function placements(o: Ornament, w: number, h: number): [number, number, number, number][] {
  const [vw, vh] = o.view;
  if (o.kind === "art") {
    const s = Math.min(w / vw, h / vh);
    return [[s, s, (w - vw * s) / 2, (h - vh * s) / 2]];
  }
  const n = stripTiles(o.view, w, h);
  const sx = w / (n * vw);
  const sy = h / vh;
  return Array.from({ length: n }, (_, i) => [sx, sy, i * vw * sx, 0]);
}

const parsed = new Map<string, Cmd[]>();

function commands(o: Ornament): Cmd[] {
  let cmds = parsed.get(o.id);
  if (!cmds) {
    cmds = parse(o.d);
    parsed.set(o.id, cmds);
  }
  return cmds;
}

/** The ornament's path in a `w × h` box at the origin. */
export function ornamentPath(k: Keeper, o: Ornament, w: number, h: number): Path {
  const b = k.keep(new k.ck.PathBuilder());
  const cmds = commands(o);
  for (const [sx, sy, ox, oy] of placements(o, w, h)) {
    const x = (v: number) => ox + v * sx;
    const y = (v: number) => oy + v * sy;
    for (const c of cmds) {
      switch (c[0]) {
        case "M":
          b.moveTo(x(c[1]), y(c[2]));
          break;
        case "L":
          b.lineTo(x(c[1]), y(c[2]));
          break;
        case "C": {
          const [, ax, ay, bx, by, ex, ey] = c;
          b.cubicTo(x(ax), y(ay), x(bx), y(by), x(ex), y(ey));
          break;
        }
        case "Z":
          b.close();
          break;
      }
    }
  }
  return k.keep(b.detach());
}
