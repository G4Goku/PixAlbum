/**
 * The layers list and the stack changes it makes: rows front first (a group as one row, its
 * members under it when open), where a dragged row may land, and grouping.
 */

import type { Element_Serialize as Element } from "@pixalbum/bindings";

export type LayerRow =
  /** A group, with its members front first. */
  | { kind: "group"; group: number; ids: number[] }
  /** An element: on its own (`group` null) or shown under its open group. */
  | { kind: "element"; id: number; group: number | null };

/** What a layers drag moves or lands on: one element, or a whole group. */
export type LayerRef = { id: number } | { group: number };

export type Side = "above" | "below";

export interface DropSpot {
  target: LayerRef;
  side: Side;
  /** The line is drawn before this row (the row count: after the last one). */
  gap: number;
}

/** Rows front first. A group shows once, where its front-most member is. */
export function layerRows(elements: readonly Element[], open: ReadonlySet<number>): LayerRow[] {
  const front = [...elements].reverse();
  const rows: LayerRow[] = [];
  const seen = new Set<number>();
  for (const e of front) {
    if (e.group === null) {
      rows.push({ kind: "element", id: e.id, group: null });
      continue;
    }
    const group = e.group;
    if (seen.has(group)) continue;
    seen.add(group);
    const ids = front.filter((m) => m.group === group).map((m) => m.id);
    rows.push({ kind: "group", group, ids });
    if (open.has(group)) for (const id of ids) rows.push({ kind: "element", id, group });
  }
  return rows;
}

export function refOf(row: LayerRow): LayerRef {
  return row.kind === "group" ? { group: row.group } : { id: row.id };
}

/**
 * Where `moving` lands when dropped on the upper or lower half of row `over`. A member stays
 * among its own group; anything else goes above or below whole groups. Null where it cannot go.
 */
export function dropSpot(
  rows: readonly LayerRow[],
  moving: LayerRow,
  over: number,
  lower: boolean,
): DropSpot | null {
  const row = rows[over];
  if (!row) return null;
  const side: Side = lower ? "below" : "above";
  if (moving.kind === "element" && moving.group !== null) {
    if (row.kind !== "element" || row.group !== moving.group) return null;
    return { target: { id: row.id }, side, gap: lower ? over + 1 : over };
  }
  if (row.kind === "element" && row.group === null) {
    return { target: { id: row.id }, side, gap: lower ? over + 1 : over };
  }
  const group = row.group as number;
  const start = rows.findIndex((r) => r.kind === "group" && r.group === group);
  let end = start;
  while (rows[end + 1]?.kind === "element" && rows[end + 1]?.group === group) end++;
  const above = row.kind === "group" && !lower;
  return { target: { group }, side: above ? "above" : "below", gap: above ? start : end + 1 };
}

function members(elements: readonly Element[], ref: LayerRef): number[] {
  if ("id" in ref) return [ref.id];
  return elements.filter((e) => e.group === ref.group).map((e) => e.id);
}

/**
 * The stack order (back to front) after moving `moving` above or below `target` in the
 * layers list, or null when nothing would change or the move is not allowed.
 */
export function moveLayers(
  elements: readonly Element[],
  moving: LayerRef,
  target: LayerRef,
  side: Side,
): number[] | null {
  const byId = new Map(elements.map((e) => [e.id, e]));
  const going = members(elements, moving);
  if (going.length === 0 || going.some((id) => !byId.has(id))) return null;
  const own = "id" in moving ? (byId.get(moving.id)?.group ?? null) : null;
  let landing: number[];
  if (own !== null) {
    if (!("id" in target) || byId.get(target.id)?.group !== own) return null;
    landing = [target.id];
  } else {
    const group = "group" in target ? target.group : (byId.get(target.id)?.group ?? null);
    landing = group !== null ? members(elements, { group }) : members(elements, target);
  }
  if (landing.length === 0 || landing.some((id) => going.includes(id))) return null;

  const front = elements.map((e) => e.id).reverse();
  const rest = front.filter((id) => !going.includes(id));
  const at = landing.map((id) => rest.indexOf(id)).filter((i) => i >= 0);
  if (at.length === 0) return null;
  rest.splice(
    side === "above" ? Math.min(...at) : Math.max(...at) + 1,
    0,
    ...front.filter((id) => going.includes(id)),
  );
  const order = rest.reverse();
  return order.every((id, i) => id === elements[i]?.id) ? null : order;
}

/** A group id that none of `elements` uses. */
export function freshGroup(elements: readonly Element[]): number {
  return elements.reduce((n, e) => Math.max(n, e.group ?? 0), 0) + 1;
}

/**
 * Grouping `ids`: the stack order with them together where the front-most one was, and their
 * new group. Null for fewer than two, or when they already are exactly one group.
 */
export function grouped(
  elements: readonly Element[],
  ids: readonly number[],
): { order: number[]; group: number } | null {
  const chosen = new Set(ids.filter((id) => elements.some((e) => e.id === id)));
  if (chosen.size < 2) return null;
  const groups = new Set(elements.filter((e) => chosen.has(e.id)).map((e) => e.group));
  const only = groups.size === 1 ? [...groups][0] : null;
  if (only != null && elements.every((e) => (e.group === only) === chosen.has(e.id))) return null;

  const front = elements.map((e) => e.id).reverse();
  const first = front.findIndex((id) => chosen.has(id));
  const before = front.slice(0, first).filter((id) => !chosen.has(id)).length;
  const rest = front.filter((id) => !chosen.has(id));
  rest.splice(before, 0, ...front.filter((id) => chosen.has(id)));
  return { order: rest.reverse(), group: freshGroup(elements) };
}

/**
 * Ungrouping `ids`: each leaves its group, and a group left with one member ends too. Returns
 * the elements that change.
 */
export function ungrouped(elements: readonly Element[], ids: readonly number[]): Element[] {
  const chosen = new Set(ids);
  const leaving = new Set(
    elements.filter((e) => chosen.has(e.id) && e.group !== null).map((e) => e.id),
  );
  const left = new Map<number, number>();
  for (const e of elements) {
    if (e.group !== null && !leaving.has(e.id)) left.set(e.group, (left.get(e.group) ?? 0) + 1);
  }
  return elements
    .filter((e) => e.group !== null && (leaving.has(e.id) || left.get(e.group) === 1))
    .map((e) => ({ ...e, group: null }));
}

/**
 * Group ids for copies of `elements` placed beside `existing`: a group copied with two or more
 * members becomes a new group, anything else is on its own.
 */
export function copyGroups(
  elements: readonly Element[],
  existing: readonly Element[],
): Map<number, number | null> {
  const count = new Map<number, number>();
  for (const e of elements) if (e.group !== null) count.set(e.group, (count.get(e.group) ?? 0) + 1);
  let next = freshGroup(existing);
  const map = new Map<number, number | null>();
  for (const [group, n] of count) map.set(group, n >= 2 ? next++ : null);
  return map;
}
