/**
 * Changing how the selected elements look from the side panel: a slider or colour picker shows
 * its value live and saves one undo step when let go; buttons save at once. Text boxes grow to
 * fit their text after a change.
 */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { commitElements, shownElements, useElements } from "./elements";
import { fitted } from "./textEdit";

/** Shows `change` applied to the selected, unlocked elements. */
export function previewSelected(change: (e: Element) => Element): void {
  const { selection, setPreview } = useElements.getState();
  const ids = new Set(selection);
  setPreview(shownElements().map((e) => (ids.has(e.id) && !e.locked ? change(e) : e)));
}

/** Saves the change on screen as one undo step. */
export async function savePreview(label: string): Promise<void> {
  const { preview, selection } = useElements.getState();
  if (!preview) return;
  const ids = new Set(selection);
  const next = await Promise.all(
    preview.map((e) => (ids.has(e.id) && e.kind === "text" ? fitted(e) : e)),
  );
  await commitElements(next, label);
}

/** Applies `change` to the selected, unlocked elements as one undo step. */
export async function changeSelected(
  change: (e: Element) => Element,
  label: string,
): Promise<void> {
  previewSelected(change);
  await savePreview(label);
}
