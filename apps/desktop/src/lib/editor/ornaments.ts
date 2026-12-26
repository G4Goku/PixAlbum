/**
 * Ornaments in the editor: the catalogue's packs, where a new one goes and how big it is, and
 * the finishes (flat colour or a metal foil) any shape can have.
 */

import type { Element_Serialize as Element, Foil } from "@pixalbum/bindings";
import { ORNAMENTS, type Ornament, type OrnamentPack } from "@pixalbum/renderer";
import type { Box, Pt } from "./geometry";

export const PACKS: { pack: OrnamentPack; name: string }[] = [
  { pack: "mandala", name: "Mandalas" },
  { pack: "floral", name: "Florals" },
  { pack: "film", name: "Film" },
];

export const inPack = (pack: OrnamentPack): Ornament[] =>
  ORNAMENTS.ornaments.filter((o) => o.pack === pack);

/** The longest side of a new piece of art, in mm, and its share of the page at most. */
const ART_MM = 50;
const ART_SHARE = 0.45;
/** Wide art (dividers) and strips start this share of the page wide. */
const WIDE_SHARE = 0.6;
const STRIP_SHARE = 0.8;
/** Art at least this many times wider than tall counts as wide. */
const WIDE = 2.5;

/** New ornaments: gold foil, except film, which is film-black. */
export const ORNAMENT_GOLD = "#C9A24A";
const FILM_BLACK = "#151417";

/** The size of a new ornament on a page: art keeps its proportions; a strip is its own height. */
export function ornamentSize(o: Ornament, page: Box): { w: number; h: number } {
  const [vw, vh] = o.view;
  const pw = page.r - page.l;
  const ph = page.b - page.t;
  if (o.kind === "strip") return { w: pw * STRIP_SHARE, h: Math.min(vh, ph / 3) };
  const aspect = vw / vh;
  if (aspect >= WIDE) {
    const w = pw * WIDE_SHARE;
    return { w, h: w / aspect };
  }
  const side = Math.min(ART_MM, Math.min(pw, ph) * ART_SHARE);
  return aspect >= 1 ? { w: side, h: side / aspect } : { w: side * aspect, h: side };
}

/**
 * A new ornament centred on `at`, sized for the page under it; with no point, in the middle of
 * the right page (or the only one).
 */
export function newOrnament(o: Ornament, pages: readonly Box[], at: Pt | null = null): Element {
  const page =
    (at && pages.find((b) => at.x >= b.l && at.x <= b.r)) ?? pages[pages.length - 1] ?? null;
  const box = page ?? { l: 0, t: 0, r: 200, b: 200 };
  const { w, h } = ornamentSize(o, box);
  const c = at ?? { x: (box.l + box.r) / 2, y: (box.t + box.b) / 2 };
  const film = o.pack === "film";
  return {
    kind: "shape",
    id: 0,
    opacity: 1,
    shadow: null,
    locked: false,
    hidden: false,
    group: null,
    rect: { x: c.x - w / 2, y: c.y - h / 2, w, h },
    rotation: 0,
    shape: "ornament",
    ornament: o.id,
    fill: film ? FILM_BLACK : ORNAMENT_GOLD,
    stroke: null,
    radiusMm: 0,
    ...(film ? {} : { foil: "gold" as const }),
  };
}

export type Finish = Foil | "colour";

export const FINISHES: { finish: Finish; name: string }[] = [
  { finish: "colour", name: "Colour" },
  { finish: "gold", name: "Gold" },
  { finish: "roseGold", name: "Rose gold" },
  { finish: "silver", name: "Silver" },
];

export const finishOf = (e: Element): Finish => (e.kind === "shape" && e.foil) || "colour";

/**
 * `e` with the finish: a foil paints the fill (a line's stroke), so a shape with no fill gets
 * the foil's middle colour to carry it; Colour keeps the fill colour as it was.
 */
export function withFinish(finish: Finish) {
  return (e: Element): Element => {
    if (e.kind !== "shape") return e;
    const next = { ...e };
    if (finish === "colour") {
      delete next.foil;
      return next;
    }
    next.foil = finish;
    if (next.shape !== "line" && !next.fill) next.fill = ORNAMENTS.foils[finish][1];
    return next;
  };
}

/** The name of an ornament element's art, for Layers. */
export const ornamentName = (id: string | null | undefined): string =>
  ORNAMENTS.ornaments.find((o) => o.id === id)?.name ?? "Ornament";
