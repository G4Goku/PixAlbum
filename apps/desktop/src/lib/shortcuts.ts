import { useEffect } from "react";
import { useProject } from "../store/project";
import { PAGE_IDS, useUi } from "../store/ui";

export const isMac = typeof navigator !== "undefined" && /Mac/i.test(navigator.userAgent);

/** "Mod+K" → ["Ctrl", "K"] on Windows, ["⌘", "K"] on macOS. */
export function shortcutKeys(shortcut: string): string[] {
  return shortcut.split("+").map((k) => (k === "Mod" ? (isMac ? "⌘" : "Ctrl") : k));
}

/** App-wide keys: Mod+K palette, Mod+, settings, Mod+N/O projects, Mod+1…4 workflow pages, F1 help. */
export function useShortcuts(): void {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "F1" && !(e.ctrlKey || e.metaKey || e.altKey || e.shiftKey)) {
        // Also while typing: F1 types nothing. The browser's own F1 does nothing useful here.
        e.preventDefault();
        useUi.getState().setHelpOpen(true);
        return;
      }
      if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey) return;
      const ui = useUi.getState();
      const key = e.key.toLowerCase();
      if (key === "k") {
        e.preventDefault();
        ui.setPaletteOpen(!ui.paletteOpen);
      } else if (e.key === ",") {
        e.preventDefault();
        ui.setSettingsOpen(true);
      } else if (key === "n") {
        e.preventDefault();
        ui.goTo("library");
        useProject.getState().setNewDialogOpen(true);
      } else if (key === "o") {
        e.preventDefault();
        ui.goTo("library");
        void useProject.getState().pickAndOpen();
      } else {
        const page = PAGE_IDS[Number(e.key) - 1];
        if (page) {
          e.preventDefault();
          ui.goTo(page);
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
}
