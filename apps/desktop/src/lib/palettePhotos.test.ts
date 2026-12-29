import { describe, expect, it, vi } from "vitest";
import { buildPhotoCommands, type PhotoActions } from "./palettePhotos";

function actions(over: Partial<PhotoActions> = {}): PhotoActions {
  return {
    mark: vi.fn(),
    undo: vi.fn(),
    redo: vi.fn(),
    undoLabel: null,
    redoLabel: null,
    showGrid: vi.fn(),
    showLoupe: vi.fn(),
    compare: vi.fn(),
    selectAll: vi.fn(),
    cameraTimes: vi.fn(),
    clientList: vi.fn(),
    contactSheet: vi.fn(),
    measureScroll: vi.fn(),
    ...over,
  };
}

describe("buildPhotoCommands", () => {
  it("offers marking with the same keys as the Library", () => {
    const a = actions();
    const cmds = buildPhotoCommands(a);
    const byId = new Map(cmds.map((c) => [c.id, c]));
    const diagnostic = "photos.measure.scroll";
    expect(cmds.every((c) => c.group === (c.id === diagnostic ? "App" : "Photos"))).toBe(true);
    byId.get(diagnostic)?.run();
    expect(a.measureScroll).toHaveBeenCalled();
    expect(byId.get("photos.rate.4")?.shortcut).toBe("4");
    expect(byId.get("photos.label.red")?.shortcut).toBe("6");
    expect(byId.get("photos.label.purple")?.shortcut).toBeUndefined();
    byId.get("photos.reject")?.run();
    expect(a.mark).toHaveBeenCalledWith({ flag: -1 });
    byId.get("photos.label.none")?.run();
    expect(a.mark).toHaveBeenCalledWith({ label: "none" });
    expect(byId.has("photos.undo")).toBe(false);
  });

  it("names what undo and redo would do", () => {
    const cmds = buildPhotoCommands(
      actions({ undoLabel: "Picked 2 photos", redoLabel: "Rated 1 photo 3 stars" }),
    );
    expect(cmds[0]?.label).toBe("Undo: Picked 2 photos");
    expect(cmds[1]?.label).toBe("Redo: Rated 1 photo 3 stars");
  });
});
