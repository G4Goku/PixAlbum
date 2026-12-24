import { describe, expect, it, vi } from "vitest";
import { buildExportCommands, type ExportActions } from "./paletteExport";

const actions = (albumOpen: boolean): ExportActions => ({
  albumOpen,
  exportAlbum: vi.fn(),
  checkAlbum: vi.fn(),
  showExports: vi.fn(),
});

describe("Export palette commands", () => {
  it("need an open album", () => {
    expect(buildExportCommands(actions(false))).toEqual([]);
  });

  it("export, check and show the files", () => {
    const a = actions(true);
    const list = buildExportCommands(a);
    expect(list.map((c) => c.label)).toEqual([
      "Export album",
      "Check album for print",
      "Show exports",
    ]);
    expect(list.every((c) => c.group === "Album")).toBe(true);
    for (const c of list) c.run();
    expect(a.exportAlbum).toHaveBeenCalledOnce();
    expect(a.checkAlbum).toHaveBeenCalledOnce();
    expect(a.showExports).toHaveBeenCalledOnce();
  });
});
