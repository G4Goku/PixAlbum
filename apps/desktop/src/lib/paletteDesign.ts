import type { PaletteCommand } from "./palette";

export interface AlbumActions {
  newAlbum: () => void;
  /** The project's albums, last changed first. */
  albums: readonly { id: string; name: string }[];
  openAlbum: (id: string) => void;
  /** The open album, or null on the album list. */
  open: { id: string; name: string } | null;
  undoLabel: string | null;
  redoLabel: string | null;
  undo: () => void;
  redo: () => void;
  hasSelection: boolean;
  addSpread: () => void;
  duplicate: () => void;
  remove: () => void;
  versions: () => void;
  /** The open album has a cover; the editor shows it now. */
  hasCover: boolean;
  onCover: boolean;
  addCover: () => void;
  openCover: () => void;
  removeCover: () => void;
  /** Opens "Copy at another size" for the open album. */
  copySize: () => void;
  /** Opens the Auto Build dialog; null where it is not offered (in the spread editor). */
  autoBuild: (() => void) | null;
  /** The album already holds photos, so a build replaces them. */
  rebuild: boolean;
  closeAlbum: () => void;
  /** The Design page's keys work now, so their shortcuts are shown. */
  keys: boolean;
}

const ALBUMS_IN_PALETTE = 5;

/** The palette's Album group, offered while a project is open. */
export function buildAlbumCommands(a: AlbumActions): PaletteCommand[] {
  const cmd = (
    id: string,
    label: string,
    run: () => void,
    shortcut?: string,
    keywords?: string[],
  ): PaletteCommand => ({
    id: `album.${id}`,
    group: "Album",
    label,
    run,
    shortcut: a.keys ? shortcut : undefined,
    keywords,
  });

  const list = a.albums
    .filter((album) => album.id !== a.open?.id)
    .slice(0, ALBUMS_IN_PALETTE)
    .map((album, i) =>
      cmd(`open.${i}`, `Open ${album.name}`, () => a.openAlbum(album.id), undefined, ["album"]),
    );
  const create = cmd("new", "New album", a.newAlbum, undefined, ["create", "book", "event"]);
  if (!a.open) return [create, ...list];

  const commands: PaletteCommand[] = [];
  if (a.undoLabel) commands.push(cmd("undo", `Undo: ${a.undoLabel}`, a.undo, "Mod+Z"));
  if (a.redoLabel) commands.push(cmd("redo", `Redo: ${a.redoLabel}`, a.redo, "Mod+Shift+Z"));
  commands.push(cmd("spread.add", "Add spread", a.addSpread, "Mod+Enter", ["page", "insert"]));
  if (a.autoBuild) {
    const label = a.rebuild ? "Rebuild spreads…" : "Auto Build album…";
    commands.push(cmd("build", label, a.autoBuild, undefined, ["auto build", "layout", "photos"]));
  }
  if (a.hasSelection) {
    commands.push(
      cmd("spread.duplicate", "Duplicate selected spreads", a.duplicate, "Mod+D", ["copy"]),
      cmd("spread.delete", "Delete selected spreads", a.remove, "Delete", ["remove"]),
    );
  }
  if (!a.hasCover) {
    commands.push(cmd("cover.add", "Add a cover", a.addCover, undefined, ["spine", "photo wrap"]));
  } else {
    if (!a.onCover) {
      commands.push(cmd("cover.open", "Open the cover", a.openCover, undefined, ["spine"]));
    }
    commands.push(cmd("cover.remove", "Remove the cover", a.removeCover, undefined, ["delete"]));
  }
  commands.push(
    cmd("versions", "Show versions", a.versions, undefined, ["history", "restore", "save version"]),
    cmd("copy.size", "Copy album at another size…", a.copySize, undefined, [
      "reflow",
      "resize",
      "parent book",
      "mini book",
    ]),
    cmd("close", `Close ${a.open.name}`, a.closeAlbum, undefined, ["all albums", "album list"]),
    create,
    ...list,
  );
  return commands;
}
