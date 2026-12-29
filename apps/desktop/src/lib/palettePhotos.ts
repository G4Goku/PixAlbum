import { LABELS } from "./filter";
import type { MarkSet } from "./marking";
import type { PaletteCommand } from "./palette";

export interface PhotoActions {
  /** Marks the photos the keyboard is on: the grid selection, or the photo in the loupe. */
  mark: (set: MarkSet) => void;
  undo: () => void;
  redo: () => void;
  /** What Undo and Redo would do, or null when there is nothing. */
  undoLabel: string | null;
  redoLabel: string | null;
  showGrid: () => void;
  showLoupe: () => void;
  compare: () => void;
  selectAll: () => void;
  cameraTimes: () => void;
  clientList: () => void;
  contactSheet: () => void;
  /** Times the grid's frames while it scrolls (a diagnostic). */
  measureScroll: () => void;
}

const capital = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);

/** The palette's Photos group, offered while a project with photos is open. */
export function buildPhotoCommands(a: PhotoActions): PaletteCommand[] {
  const cmd = (
    id: string,
    label: string,
    run: () => void,
    shortcut?: string,
    keywords?: string[],
  ): PaletteCommand => ({ id: `photos.${id}`, group: "Photos", label, run, shortcut, keywords });

  const rate = [1, 2, 3, 4, 5].map((n) =>
    cmd(`rate.${n}`, `Rate ${n} star${n === 1 ? "" : "s"}`, () => a.mark({ rating: n }), `${n}`, [
      "rating",
      "stars",
    ]),
  );
  const labels = LABELS.map((l, i) =>
    cmd(`label.${l}`, `Label ${l}`, () => a.mark({ label: l }), i < 4 ? `${i + 6}` : undefined, [
      "colour",
      "color",
    ]),
  );
  const history: PaletteCommand[] = [];
  if (a.undoLabel) history.push(cmd("undo", `Undo: ${a.undoLabel}`, a.undo, "Mod+Z"));
  if (a.redoLabel) history.push(cmd("redo", `Redo: ${a.redoLabel}`, a.redo, "Mod+Shift+Z"));

  return [
    ...history,
    cmd("pick", "Pick", () => a.mark({ flag: 1 }), "P", ["flag", "keep"]),
    cmd("reject", "Reject", () => a.mark({ flag: -1 }), "X", ["flag", "discard"]),
    cmd("unflag", "Unflag", () => a.mark({ flag: 0 }), "U", ["flag", "clear"]),
    ...rate,
    cmd("rate.0", "Clear rating", () => a.mark({ rating: 0 }), "0", ["stars", "no rating"]),
    ...labels,
    cmd("label.none", "Clear label", () => a.mark({ label: "none" }), undefined, [
      "colour",
      "color",
    ]),
    cmd("select.all", "Select all photos", a.selectAll, "Mod+A"),
    cmd("view.grid", "Show grid", a.showGrid, "G", ["thumbnails"]),
    cmd("view.loupe", "Show loupe", a.showLoupe, "Space", ["large", "preview", "view"]),
    cmd("view.compare", "Compare selected photos", a.compare, "C", ["side by side"]),
    cmd("cameras", "Camera times…", a.cameraTimes, undefined, [
      "sync",
      "clock",
      "time zone",
      "offset",
    ]),
    cmd("names", "Select from a list of file names…", a.clientList, undefined, [
      "client",
      "favourites",
      "picks",
      "paste",
    ]),
    cmd("contact", "Contact sheet of photos…", a.contactSheet, undefined, [
      "pdf",
      "print",
      "proof sheet",
      "client",
    ]),
    {
      ...cmd("measure.scroll", "Measure grid scrolling", a.measureScroll, undefined, [
        "performance",
        "fps",
        "frames",
        "smooth",
      ]),
      group: "App" as const,
    },
  ].map((c) => (c.id.startsWith("photos.label.") ? { ...c, label: capital(c.label) } : c));
}
