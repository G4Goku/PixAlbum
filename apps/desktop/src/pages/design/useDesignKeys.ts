import { useEffect } from "react";
import { typingOrDialog } from "../../lib/keys";
import { spreadIds, useAlbum } from "../../store/album";
import { useEditor } from "../../store/editor";

/**
 * Keys of an open album: Ctrl+Z undo, Ctrl+Shift+Z or Ctrl+Y redo, ←/→ move between spreads
 * (Shift extends), Home/End, Ctrl+A select all, Esc clears the selection, Ctrl+Enter adds a
 * spread after the selection, Ctrl+D duplicates, Delete removes, Alt+←/→ moves the selected
 * spreads, Enter opens the current spread in the editor.
 */
export function useDesignKeys(enabled: boolean): void {
  useEffect(() => {
    if (!enabled) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || typingOrDialog(e)) return;
      if (handle(e)) e.preventDefault();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [enabled]);
}

function handle(e: KeyboardEvent): boolean {
  const a = useAlbum.getState();
  const key = e.key;
  const lower = key.toLowerCase();
  const horizontal = key === "ArrowLeft" || key === "ArrowRight";
  const delta = key === "ArrowLeft" || key === "ArrowUp" ? -1 : 1;

  if (e.altKey) {
    if (!horizontal || e.ctrlKey || e.metaKey) return false;
    void a.moveSelected(delta);
    return true;
  }
  if (e.ctrlKey || e.metaKey) {
    if ((lower === "z" && e.shiftKey) || (lower === "y" && !e.shiftKey)) {
      void a.redo();
      return true;
    }
    if (lower === "z") {
      void a.undo();
      return true;
    }
    if (lower === "a" && !e.shiftKey) {
      a.selectAll();
      return true;
    }
    if (key === "Enter" && !e.shiftKey) {
      void a.addSpread();
      return true;
    }
    if (lower === "d" && !e.shiftKey) {
      void a.duplicateSelected();
      return true;
    }
    return false;
  }
  if (horizontal || key === "ArrowUp" || key === "ArrowDown") {
    a.step(delta, e.shiftKey);
    return true;
  }
  if (key === "Home" || key === "End") {
    const order = spreadIds(a.view);
    const id = key === "Home" ? order[0] : order[order.length - 1];
    if (id !== undefined) a.select(id, e.shiftKey ? "range" : "only");
    return true;
  }
  if (key === "Enter" && !e.shiftKey && a.cursor !== null) {
    useEditor.getState().openSpread(a.cursor);
    return true;
  }
  if (key === "Delete" || key === "Backspace") {
    void a.deleteSelected();
    return true;
  }
  if (key === "Escape" && a.selection.length > 0) {
    a.clearSelection();
    return true;
  }
  return false;
}
