import { useEffect } from "react";
import { typingOrDialog } from "../../../lib/keys";
import { useAlbum } from "../../../store/album";
import { actualSize, stepSpread, useEditor, zoomStep } from "../../../store/editor";
import { endNudge } from "../../../store/elements";
import { useProof } from "../../../store/proof";
import { elementKey, elementKeyUp } from "./elementKeys";

/**
 * Keys of the spread editor: Ctrl+0 fits, Ctrl+1 shows actual size, Ctrl+= and Ctrl+- zoom,
 * Ctrl+; shows or hides guides, PageUp/PageDown and Home/End move between spreads, Esc goes
 * back to all spreads, Ctrl+Z undoes and Ctrl+Shift+Z or Ctrl+Y redoes. Element keys
 * (`elementKey`) come first.
 */
export function useEditorKeys(enabled: boolean): void {
  useEffect(() => {
    if (!enabled) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || typingOrDialog(e)) return;
      if (elementKey(e) || handle(e)) e.preventDefault();
    };
    const onBlur = () => void endNudge();
    window.addEventListener("keydown", onKey);
    window.addEventListener("keyup", elementKeyUp);
    window.addEventListener("blur", onBlur);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("keyup", elementKeyUp);
      window.removeEventListener("blur", onBlur);
      void endNudge();
    };
  }, [enabled]);
}

function handle(e: KeyboardEvent): boolean {
  const editor = useEditor.getState();
  const album = useAlbum.getState();
  const key = e.key;
  const lower = key.toLowerCase();
  if (e.altKey) return false;
  if (e.ctrlKey || e.metaKey) {
    if ((lower === "z" && e.shiftKey) || (lower === "y" && !e.shiftKey)) {
      void endNudge().then(() => album.redo());
      return true;
    }
    if (lower === "z") {
      void endNudge().then(() => album.undo());
      return true;
    }
    if (key === "0") editor.setView(null);
    else if (key === "1") actualSize();
    else if (key === "=" || key === "+") zoomStep(1);
    else if (key === "-" || key === "_") zoomStep(-1);
    else if (key === ";") editor.toggleGuides();
    else if (lower === "y" && e.shiftKey) useProof.getState().toggle();
    else return false;
    return true;
  }
  if (key === "PageUp" || key === "PageDown") {
    stepSpread(key === "PageUp" ? -1 : 1);
    return true;
  }
  if (key === "Home" || key === "End") {
    const spreads = album.view?.album.spreads ?? [];
    const target = key === "Home" ? spreads[0] : spreads[spreads.length - 1];
    if (target) editor.openSpread(target.id);
    return true;
  }
  if (key === "Escape") {
    editor.closeSpread();
    return true;
  }
  return false;
}
