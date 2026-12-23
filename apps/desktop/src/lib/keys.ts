import { useAlbum } from "../store/album";
import { useProject } from "../store/project";
import { useUi } from "../store/ui";

/** Keys go to text boxes, lists and dialogs before page shortcuts. */
export function typingOrDialog(e: KeyboardEvent): boolean {
  const t = e.target;
  if (t instanceof HTMLElement) {
    if (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName)) return true;
    // A focused button keeps Enter and Space for itself.
    if (["BUTTON", "A"].includes(t.tagName) && (e.key === "Enter" || e.key === " ")) return true;
    if (t.closest("dialog[open]")) return true;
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
