import { useAlbum } from "../store/album";
import { useProject } from "../store/project";
import { useUi } from "../store/ui";

/** Inputs that take no text: they keep only their own keys (`CONTROL_KEYS`). */
const CONTROLS = new Set(["range", "checkbox", "radio", "button", "submit", "reset", "color"]);
const CONTROL_KEYS = new Set([
  "ArrowLeft",
  "ArrowRight",
  "ArrowUp",
  "ArrowDown",
  "Home",
  "End",
  "PageUp",
  "PageDown",
  " ",
  "Enter",
]);

/**
 * Keys go to text boxes, lists and dialogs before page shortcuts. A slider or checkbox keeps
 * only the keys it uses, so Ctrl+Z still undoes after one is moved.
 */
export function typingOrDialog(e: KeyboardEvent): boolean {
  const t = e.target;
  if (t instanceof HTMLElement) {
    if (t.closest("dialog[open]")) return true;
    if (t instanceof HTMLInputElement && CONTROLS.has(t.type)) {
      if (CONTROL_KEYS.has(e.key)) return true;
    } else if (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName)) {
      return true;
    }
    // A focused button keeps Enter and Space for itself.
    if (["BUTTON", "A"].includes(t.tagName) && (e.key === "Enter" || e.key === " ")) return true;
  }
  const ui = useUi.getState();
  return (
    ui.paletteOpen ||
    ui.settingsOpen ||
    ui.libraryDialog !== null ||
    useProject.getState().newDialogOpen ||
    useAlbum.getState().dialog !== null
  );
}
