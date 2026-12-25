// Album helpers for the Design page: sizes in the preset's unit, custom sizes, and spread
// selection and moves. Pure, so they are tested without the app.
import type { Binding, Preset_Serialize as Preset, PresetGroup, Unit } from "@pixalbum/bindings";

const MM_PER: Record<Unit, number> = { in: 25.4, mm: 1, cm: 10 };

/** A length in `unit`, without trailing zeros: 12, 30.5, 297. */
function amount(mm: number, unit: Unit): number {
  return Number((mm / MM_PER[unit]).toFixed(unit === "mm" ? 0 : 1));
}

/** One length in `unit`: "4 mm", "0.16 in", "0.4 cm". */
export function lengthText(mm: number, unit: Unit): string {
  return `${Number((mm / MM_PER[unit]).toFixed(unit === "in" ? 2 : 1))} ${unit}`;
}

/** "12 × 12 in", "297 × 210 mm". */
export function sizeText(wMm: number, hMm: number, unit: Unit): string {
  return `${amount(wMm, unit)} × ${amount(hMm, unit)} ${unit}`;
}

/** Rust `f64` fields arrive as `number | null` (NaN becomes null); presets are checked, so 0. */
export function mm(v: number | null): number {
  return v ?? 0;
}

/** One page. */
export function pageSize(preset: Preset): string {
  return sizeText(mm(preset.page.w), mm(preset.page.h), preset.unit);
}

/** The open spread, as printed (both pages of a book, or the whole sheet). */
export function spreadSize(preset: Preset): string {
  return sizeText(mm(preset.page.w) * preset.pagesPerSpread, mm(preset.page.h), preset.unit);
}

/** Width over height of the open spread. */
export function spreadAspect(preset: Preset): number {
  const h = mm(preset.page.h);
  return h > 0 ? (mm(preset.page.w) * preset.pagesPerSpread) / h : 1;
}

export const BINDING_NAMES: Record<Binding, string> = {
  layflat: "Lay-flat book",
  flushMount: "Flush-mount book",
  pressBook: "Press book",
  sheet: "Sheet album",
};

export const GROUP_NAMES: Record<PresetGroup, string> = {
  square: "Square books",
  portrait: "Portrait books",
  landscape: "Landscape books",
  paper: "A4 and A3",
  sheet: "Sheet albums",
  magazine: "Magazine",
  custom: "Your sizes",
};

/** Presets by group, in the order of `GROUP_NAMES`, leaving out empty groups. */
export function groupPresets(presets: readonly Preset[]): [PresetGroup, Preset[]][] {
  return (Object.keys(GROUP_NAMES) as PresetGroup[])
    .map((g): [PresetGroup, Preset[]] => [g, presets.filter((p) => p.group === g)])
    .filter(([, list]) => list.length > 0);
}

/** The same print size: page and pages a spread (as `reflow_album` checks it). */
export function sameSize(a: Preset, b: Preset): boolean {
  return a.page.w === b.page.w && a.page.h === b.page.h && a.pagesPerSpread === b.pagesPerSpread;
}

/** A copy's name when none is given, as `copy_name`: "Anu & Rahul, Square 12 × 12". */
export function copyName(album: string, preset: Preset): string {
  return `${album}, ${preset.name}`;
}

export function spreadsText(n: number): string {
  return n === 1 ? "1 spread" : `${n} spreads`;
}

/** Margins each binding needs, as in the built-in sizes. */
const BINDING_MARGINS: Record<Binding, { bleedMm: number; safeMm: number; gutterMm: number }> = {
  layflat: { bleedMm: 5, safeMm: 8, gutterMm: 6 },
  flushMount: { bleedMm: 5, safeMm: 8, gutterMm: 8 },
  pressBook: { bleedMm: 3, safeMm: 6, gutterMm: 12 },
  sheet: { bleedMm: 5, safeMm: 10, gutterMm: 10 },
};

/** A page size the user types in. */
export interface CustomSize {
  name: string;
  /** Page width and height in `unit`. */
  w: number;
  h: number;
  unit: Unit;
  binding: Binding;
  pagesPerSpread: 1 | 2;
}

const MIN_PAGE_MM = 25;
const MAX_PAGE_MM = 1500;

/** Why the size cannot be printed, or null when it can (the app checks again). */
export function checkCustomSize(size: CustomSize): string | null {
  const k = MM_PER[size.unit];
  const fits = (v: number) =>
    Number.isFinite(v) && v * k >= MIN_PAGE_MM - 0.01 && v * k <= MAX_PAGE_MM + 0.01;
  if (fits(size.w) && fits(size.h)) return null;
  const min = Math.ceil(amount(MIN_PAGE_MM, size.unit));
  const max = Math.floor(amount(MAX_PAGE_MM, size.unit));
  return `Pages can be ${min} to ${max} ${size.unit} on each side.`;
}

/** A preset for a custom size; the app gives it an id when it is saved. */
export function customPreset(size: CustomSize): Preset {
  const k = MM_PER[size.unit];
  const page = { w: round2(size.w * k), h: round2(size.h * k) };
  const name = size.name.trim() || `${sizeText(page.w, page.h, size.unit)} custom`;
  return {
    id: "",
    name,
    group: "custom",
    binding: size.binding,
    page,
    pagesPerSpread: size.pagesPerSpread,
    ...BINDING_MARGINS[size.binding],
    dpi: 300,
    color: "srgb",
    file: { kind: "jpeg", quality: 98 },
    naming: "{album}_{spread:02}",
    unit: size.unit,
  };
}

function round2(v: number): number {
  return Math.round(v * 100) / 100;
}

/** Spread ids from `anchor` to `id`, in album order (just `id` without an anchor). */
export function selectRange(order: readonly number[], anchor: number | null, id: number): number[] {
  const a = anchor === null ? -1 : order.indexOf(anchor);
  const b = order.indexOf(id);
  if (b < 0) return [];
  if (a < 0) return [id];
  return order.slice(Math.min(a, b), Math.max(a, b) + 1);
}

/** Where new spreads go: after the last selected one, else at the end. */
export function insertPosition(order: readonly number[], selection: readonly number[]): number {
  const last = Math.max(-1, ...selection.map((id) => order.indexOf(id)));
  return last < 0 ? order.length : last + 1;
}

/**
 * The `to` of a move one step left or right (`MoveSpreads`: where the first moved spread lands),
 * or null when the spreads are already at that end.
 */
export function stepTarget(
  order: readonly number[],
  ids: readonly number[],
  delta: -1 | 1,
): number | null {
  const at = order.map((id, i) => (ids.includes(id) ? i : -1)).filter((i) => i >= 0);
  const first = at[0];
  if (first === undefined) return null;
  const together = at[at.length - 1] === first + at.length - 1;
  const to = first + delta;
  if (to < 0 || to > order.length - at.length) return together ? null : first;
  return to;
}

/** The `to` of a drop into the gap before position `gap` (0 … length) of the current order. */
export function dropTarget(order: readonly number[], ids: readonly number[], gap: number): number {
  return order.slice(0, gap).filter((id) => !ids.includes(id)).length;
}

/** Whether moving `ids` to `to` would change the order. */
export function moveChanges(order: readonly number[], ids: readonly number[], to: number): boolean {
  const moved = order.filter((id) => ids.includes(id));
  const rest = order.filter((id) => !ids.includes(id));
  const after = [...rest.slice(0, to), ...moved, ...rest.slice(to)];
  return after.some((id, i) => id !== order[i]);
}
