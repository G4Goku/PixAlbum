import type {
  ClientFileView,
  CommentView_Serialize as CommentView,
  Element_Serialize as Element,
  ImportedView,
  PageStatusView,
  SpreadState,
} from "@pixalbum/bindings";
import { hits } from "./editor/hit";

/** A client's comment as the editor shows it: numbered on its spread. */
export interface Numbered extends CommentView {
  /** From 1 on its spread, in the order the comments were made; stays when one is done. */
  n: number;
}

/**
 * Numbers each spread's comments by proof round, then time, so the numbers stay put while
 * comments are marked done.
 */
export function numbered(list: readonly CommentView[]): Numbered[] {
  const sorted = [...list].sort(
    (a, b) => a.spread - b.spread || a.round - b.round || a.at.localeCompare(b.at),
  );
  let spread = -1;
  let n = 0;
  return sorted.map((c) => {
    n = c.spread === spread ? n + 1 : 1;
    spread = c.spread;
    return { ...c, n };
  });
}

/** One spread's comments, open first, each kept in its number's order. */
export function onSpread(list: readonly Numbered[], spread: number): Numbered[] {
  return list
    .filter((c) => c.spread === spread)
    .sort((a, b) => Number(a.done) - Number(b.done) || a.n - b.n);
}

/** Open comments by spread id; comments on spreads no longer in the album are not counted. */
export function openCounts(list: readonly CommentView[]): Map<number, number> {
  const counts = new Map<number, number>();
  for (const c of list) {
    if (!c.done && c.spread !== 0) counts.set(c.spread, (counts.get(c.spread) ?? 0) + 1);
  }
  return counts;
}

/**
 * The next spread after `current` (in `order`: the cover first when there is one) with open
 * comments, going round to the start; null when no other spread has any.
 */
export function nextSpread(
  order: readonly number[],
  counts: ReadonlyMap<number, number>,
  current: number | null,
): number | null {
  const at = current === null ? -1 : order.indexOf(current);
  for (let step = 1; step <= order.length; step++) {
    const id = order[(at + step) % order.length];
    if (id !== undefined && id !== current && (counts.get(id) ?? 0) > 0) return id;
  }
  return null;
}

/** A pin's place on screen: `x`, `y` are fractions of the trim, `origin` its top-left there. */
export function pinPoint(
  pin: CommentView["pin"],
  origin: { x: number; y: number },
  trim: { w: number; h: number },
  zoom: number,
): { left: number; top: number } | null {
  if (!pin) return null;
  const [x, y] = pin;
  return { left: origin.x + (x ?? 0) * trim.w * zoom, top: origin.y + (y ?? 0) * trim.h * zoom };
}

/**
 * The front-most photo frame under a pin, as the app finds the photo it names: locked frames
 * count, hidden ones (which do not print) do not; null over the background.
 */
export function frameUnder(
  elements: readonly Element[],
  pin: CommentView["pin"],
  trim: { w: number; h: number },
): Element | null {
  if (!pin) return null;
  const p = { x: (pin[0] ?? 0) * trim.w, y: (pin[1] ?? 0) * trim.h };
  for (let i = elements.length - 1; i >= 0; i--) {
    const e = elements[i] as Element;
    if (e.kind === "photo" && !e.hidden && hits(e, p, 0)) return e;
  }
  return null;
}

function day(iso: string, locale?: string): string {
  const at = new Date(iso);
  if (Number.isNaN(at.getTime())) return "";
  return at.toLocaleDateString(locale, { day: "numeric", month: "short" });
}

function plural(n: number, word: string): string {
  return `${n} ${word}${n === 1 ? "" : "s"}`;
}

/** "Asha on proof 2, saved 29 Dec: 5 comments, 1 open". */
export function fileLine(file: ClientFileView, locale?: string): string {
  const saved = day(file.savedAt, locale);
  const when = saved ? `, saved ${saved}` : "";
  const open = file.comments > 0 ? `, ${file.open} open` : "";
  return `${file.client} on proof ${file.round}${when}: ${plural(file.comments, "comment")}${open}`;
}

/** The toast after an import: "Imported 5 comments (3 new) from Asha on proof 2: …". */
export function importedLine(got: ImportedView): string {
  return `Imported ${got.summary}.`;
}

/** Where the client stands on the open spread, in a line for the Comments panel. */
export function stateLine(page: PageStatusView | undefined, cover = false): string {
  const it = cover ? "the cover" : "this spread";
  switch (page?.state) {
    case "approved":
      return `${page.client} approved ${it} on proof ${page.round}.`;
    case "changes":
      return `${page.client} asked for changes on proof ${page.round}.`;
    case "changed":
      return `Changed since proof ${page.proofed}.`;
    case "waiting":
      return `Waiting for the client's answer to proof ${page.proofed}.`;
    default:
      return "Not in a proof yet.";
  }
}

/** The mark on a strip thumbnail, or null for none. */
export function stripMark(
  state: SpreadState | undefined,
): { kind: "approved" | "changes" | "changed"; label: string } | null {
  switch (state) {
    case "approved":
      return { kind: "approved", label: "approved by the client" };
    case "changes":
      return { kind: "changes", label: "the client asked for changes" };
    case "changed":
      return { kind: "changed", label: "changed since the proof" };
    default:
      return null;
  }
}

/** "3–5, 8" from [3, 4, 5, 8]. */
export function ranges(numbers: readonly number[]): string {
  const sorted = [...numbers].sort((a, b) => a - b);
  const runs: [number, number][] = [];
  for (const n of sorted) {
    const last = runs[runs.length - 1];
    if (last && last[1] + 1 === n) last[1] = n;
    else runs.push([n, n]);
  }
  return runs.map(([a, b]) => (a === b ? `${a}` : `${a}–${b}`)).join(", ");
}

const WHY: [SpreadState, string][] = [
  ["changes", "needs changes"],
  ["changed", "changed since the proof"],
  ["waiting", "no answer yet"],
  ["new", "not in a proof yet"],
];

/**
 * The Export page's note on pages the client has not approved as they are now, e.g. "Not
 * approved by the client: spread 3 (needs changes); spreads 6–9 (no answer yet)". `number`
 * gives a spread's number from 1, 0 for the cover. Empty before any proof, or when all are.
 */
export function notApprovedLine(
  pages: readonly PageStatusView[],
  number: (spread: number) => number,
): string {
  if (!pages.some((p) => p.proofed > 0)) return "";
  const parts: string[] = [];
  for (const [state, why] of WHY) {
    const numbers = pages.filter((p) => p.state === state).map((p) => number(p.spread));
    if (numbers.length === 0) continue;
    const names: string[] = [];
    if (numbers.includes(0)) names.push("the cover");
    const spreads = numbers.filter((n) => n > 0);
    if (spreads.length > 0) {
      names.push(`${spreads.length === 1 ? "spread" : "spreads"} ${ranges(spreads)}`);
    }
    parts.push(`${names.join(" and ")} (${why})`);
  }
  return parts.length ? `Not approved by the client: ${parts.join("; ")}.` : "";
}
