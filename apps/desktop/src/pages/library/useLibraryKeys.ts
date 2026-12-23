import { useEffect } from "react";
import { typingOrDialog } from "../../lib/keys";
import { markForKey } from "../../lib/marking";
import { useMarks } from "../../store/marks";
import { usePhotos } from "../../store/photos";

/**
 * Library keys. Everywhere: 0–5 stars, 6–9 labels, P/X/U flags (Shift also moves on), Ctrl+Z
 * undo, Ctrl+Shift+Z or Ctrl+Y redo. Grid: arrows move (Shift extends), Home/End, Ctrl+A, Esc
 * clears the selection, Space/Enter open the loupe, C compares. Loupe: ←/→ step, I shows
 * details, Esc/Enter/G back to the grid. Compare: ←/→ move between the compared photos, Enter
 * opens one, Esc/G back.
 */
export function useLibraryKeys(enabled: boolean): void {
  useEffect(() => {
    if (!enabled) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || e.altKey || typingOrDialog(e)) return;
      const p = usePhotos.getState();
      const mod = e.ctrlKey || e.metaKey;
      const handled = mod ? withMod(e, p) : plain(e, p);
      if (handled) e.preventDefault();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [enabled]);
}

type Photos = ReturnType<typeof usePhotos.getState>;

function withMod(e: KeyboardEvent, p: Photos): boolean {
  const key = e.key.toLowerCase();
  if (key === "a" && !e.shiftKey && p.view === "grid") {
    p.selectAll();
    return true;
  }
  if ((key === "z" && e.shiftKey) || (key === "y" && !e.shiftKey)) {
    void useMarks.getState().redo();
    return true;
  }
  if (key === "z") {
    void useMarks.getState().undo();
    return true;
  }
  return false;
}

function plain(e: KeyboardEvent, p: Photos): boolean {
  const shift = e.shiftKey;
  const key = e.key;
  const lower = key.toLowerCase();

  const mark = markForKey(e);
  if (mark) {
    void useMarks.getState().markFromKey(mark);
    return true;
  }
  if (lower === "g" && !shift) {
    p.setView("grid");
    return true;
  }
  if (lower === "c" && !shift && p.view !== "compare") {
    p.openCompare();
    return true;
  }

  if (p.view === "compare") {
    if (key === "ArrowLeft" || key === "ArrowRight") {
      p.stepCompare(key === "ArrowLeft" ? -1 : 1);
      return true;
    }
    if (key === "Enter" || key === " ") {
      p.setView("loupe");
      return true;
    }
    if (key === "Escape") {
      p.setView("grid");
      return true;
    }
    return false;
  }

  if (p.view === "loupe") {
    if (key === "ArrowLeft" || key === "ArrowUp" || key === "ArrowRight" || key === "ArrowDown") {
      p.move(key === "ArrowLeft" || key === "ArrowUp" ? -1 : 1, false);
      return true;
    }
    if (key === "Escape" || key === "Enter" || key === " ") {
      p.setView("grid");
      return true;
    }
    if (lower === "i" && !shift) {
      p.toggleInfo();
      return true;
    }
    return false;
  }

  // Grid.
  const steps: Record<string, number> = {
    ArrowLeft: -1,
    ArrowRight: 1,
    ArrowUp: -p.columns,
    ArrowDown: p.columns,
  };
  const step = steps[key];
  if (step !== undefined) {
    p.move(step, shift);
    return true;
  }
  if (key === "Home" || key === "End") {
    const ids = p.list?.ids ?? [];
    const id = key === "Home" ? ids[0] : ids[ids.length - 1];
    if (id !== undefined) p.jump(id, shift);
    return true;
  }
  if (key === "Enter" || key === " ") {
    p.setView("loupe");
    return true;
  }
  if (key === "Escape" && p.selection.ids.size > 0) {
    p.clearSelection();
    return true;
  }
  return false;
}
