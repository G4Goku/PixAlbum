/**
 * Selection in a photo list. Ids, not positions, so a selection survives sorting and filtering.
 * `focus` is the photo the keyboard is on (and the loupe shows); `anchor` is where a Shift range
 * starts.
 */
export interface Selection {
  ids: ReadonlySet<number>;
  focus: number | null;
  anchor: number | null;
}

export const EMPTY_SELECTION: Selection = { ids: new Set(), focus: null, anchor: null };

export interface ClickMods {
  /** Shift: select the range from the anchor. */
  range: boolean;
  /** Ctrl (⌘ on macOS): add or remove one photo. */
  toggle: boolean;
}

function only(id: number): Selection {
  return { ids: new Set([id]), focus: id, anchor: id };
}

function between(order: readonly number[], a: number, b: number): number[] {
  const i = order.indexOf(a);
  const j = order.indexOf(b);
  if (i < 0 || j < 0) return [b];
  return order.slice(Math.min(i, j), Math.max(i, j) + 1);
}

/** A click on `id`: select only it, toggle it (Ctrl), or select a range (Shift). */
export function clickSelect(
  sel: Selection,
  order: readonly number[],
  id: number,
  mods: ClickMods,
): Selection {
  if (mods.range && sel.anchor !== null) {
    const ids = new Set(mods.toggle ? sel.ids : []);
    for (const x of between(order, sel.anchor, id)) ids.add(x);
    return { ids, focus: id, anchor: sel.anchor };
  }
  if (mods.toggle) {
    const ids = new Set(sel.ids);
    if (ids.has(id)) ids.delete(id);
    else ids.add(id);
    return { ids, focus: id, anchor: id };
  }
  return only(id);
}

/**
 * Moves the focus by `delta` places (±1 for left/right, ±columns for up/down), clamped to the
 * list. With `extend` (Shift) the range from the anchor is selected; otherwise only the new photo.
 */
export function moveFocus(
  sel: Selection,
  order: readonly number[],
  delta: number,
  extend: boolean,
): Selection {
  if (order.length === 0) return EMPTY_SELECTION;
  const at = sel.focus === null ? -1 : order.indexOf(sel.focus);
  const next =
    at < 0
      ? delta < 0
        ? order.length - 1
        : 0
      : Math.min(order.length - 1, Math.max(0, at + delta));
  return jumpTo(sel, order, order[next] as number, extend);
}

/** Puts the focus on `id` (Home, End, a filmstrip click), selecting like {@link moveFocus}. */
export function jumpTo(
  sel: Selection,
  order: readonly number[],
  id: number,
  extend: boolean,
): Selection {
  if (!extend || sel.anchor === null) return only(id);
  return { ids: new Set(between(order, sel.anchor, id)), focus: id, anchor: sel.anchor };
}

export function selectAll(order: readonly number[]): Selection {
  const focus = order[0] ?? null;
  return { ids: new Set(order), focus, anchor: focus };
}

/** Drops photos that left the list (a new filter, a re-import), keeping the rest. */
export function keepListed(sel: Selection, listed: ReadonlySet<number>): Selection {
  const ids = new Set([...sel.ids].filter((id) => listed.has(id)));
  const focus = sel.focus !== null && listed.has(sel.focus) ? sel.focus : null;
  const anchor = sel.anchor !== null && listed.has(sel.anchor) ? sel.anchor : focus;
  if (ids.size === sel.ids.size && focus === sel.focus && anchor === sel.anchor) return sel;
  return { ids, focus, anchor };
}

/** The selected photos in list order: what compare shows and what marking will act on. */
export function selectedInOrder(sel: Selection, order: readonly number[]): number[] {
  return order.filter((id) => sel.ids.has(id));
}

/**
 * Like {@link keepListed}, but when the focused photo left the list (it no longer matches the
 * filter after marking), the keyboard moves to the next photo that is still listed, or the one
 * before it at the end. Culling then carries on where it was.
 */
export function keepListedFollowing(
  sel: Selection,
  before: readonly number[],
  listed: ReadonlySet<number>,
): Selection {
  const kept = keepListed(sel, listed);
  if (sel.focus === null || kept.focus !== null) return kept;
  const at = before.indexOf(sel.focus);
  let next = before.slice(at + 1).find((id) => listed.has(id));
  for (let i = at - 1; next === undefined && i >= 0; i--) {
    const id = before[i] as number;
    if (listed.has(id)) next = id;
  }
  if (next === undefined) return kept;
  return { ids: kept.ids.size > 0 ? kept.ids : new Set([next]), focus: next, anchor: next };
}
