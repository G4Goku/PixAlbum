import { describe, expect, it, vi } from "vitest";
import { type AlbumActions, buildAlbumCommands } from "./paletteDesign";

function actions(over: Partial<AlbumActions> = {}): AlbumActions {
  return {
    newAlbum: vi.fn(),
    albums: [
      { id: "a1", name: "Wedding" },
      { id: "a2", name: "Reception" },
    ],
    openAlbum: vi.fn(),
    open: null,
    undoLabel: null,
    redoLabel: null,
    undo: vi.fn(),
    redo: vi.fn(),
    hasSelection: false,
    addSpread: vi.fn(),
    duplicate: vi.fn(),
    remove: vi.fn(),
    versions: vi.fn(),
    copySize: vi.fn(),
    autoBuild: vi.fn(),
    rebuild: false,
    closeAlbum: vi.fn(),
    keys: true,
    ...over,
  };
}

const labels = (a: AlbumActions) => buildAlbumCommands(a).map((c) => c.label);

describe("Album palette commands", () => {
  it("offers a new album and the project's albums on the list", () => {
    const a = actions();
    expect(labels(a)).toEqual(["New album", "Open Wedding", "Open Reception"]);
    buildAlbumCommands(a)[2]?.run();
    expect(a.openAlbum).toHaveBeenCalledWith("a2");
  });

  it("offers spread commands for the open album and leaves it out of Open", () => {
    const a = actions({ open: { id: "a1", name: "Wedding" }, undoLabel: "Added 1 spread" });
    expect(labels(a)).toEqual([
      "Undo: Added 1 spread",
      "Add spread",
      "Auto Build album…",
      "Show versions",
      "Copy album at another size…",
      "Close Wedding",
      "New album",
      "Open Reception",
    ]);
  });

  it("offers Auto Build, as a rebuild once the album holds photos, not in the spread editor", () => {
    const open = { id: "a1", name: "Wedding" };
    const a = actions({ open, rebuild: true });
    expect(labels(a)).toContain("Rebuild spreads…");
    buildAlbumCommands(a)
      .find((c) => c.id === "album.build")
      ?.run();
    expect(a.autoBuild).toHaveBeenCalled();
    expect(labels(actions({ open, autoBuild: null })).some((l) => l.includes("Build"))).toBe(false);
  });

  it("offers a copy at another size only with an album open", () => {
    const a = actions({ open: { id: "a1", name: "Wedding" } });
    buildAlbumCommands(a)
      .find((c) => c.id === "album.copy.size")
      ?.run();
    expect(a.copySize).toHaveBeenCalled();
    expect(labels(actions())).not.toContain("Copy album at another size…");
  });

  it("offers duplicate and delete only with a selection", () => {
    const a = actions({ open: { id: "a1", name: "Wedding" }, hasSelection: true });
    const cmds = buildAlbumCommands(a);
    expect(cmds.map((c) => c.id)).toContain("album.spread.duplicate");
    cmds.find((c) => c.id === "album.spread.delete")?.run();
    expect(a.remove).toHaveBeenCalled();
  });

  it("shows shortcuts only where the Design keys work", () => {
    const open = { id: "a1", name: "Wedding" };
    const withKeys = buildAlbumCommands(actions({ open, undoLabel: "x", keys: true }));
    const without = buildAlbumCommands(actions({ open, undoLabel: "x", keys: false }));
    expect(withKeys.find((c) => c.id === "album.undo")?.shortcut).toBe("Mod+Z");
    expect(without.every((c) => c.shortcut === undefined)).toBe(true);
    expect(withKeys.every((c) => c.group === "Album")).toBe(true);
  });
});
