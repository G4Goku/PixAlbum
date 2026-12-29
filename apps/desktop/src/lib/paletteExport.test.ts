import { describe, expect, it, vi } from "vitest";
import { buildExportCommands, type ExportActions } from "./paletteExport";

const actions = (albumOpen: boolean, hasComments = false): ExportActions => ({
  albumOpen,
  exportAlbum: vi.fn(),
  checkAlbum: vi.fn(),
  showExports: vi.fn(),
  makeProof: vi.fn(),
  showProof: vi.fn(),
  importComments: vi.fn(),
  hasComments,
  nextComment: vi.fn(),
});

describe("Export palette commands", () => {
  it("need an open album", () => {
    expect(buildExportCommands(actions(false))).toEqual([]);
  });

  it("export, check, show the files, make a proof and import comments", () => {
    const a = actions(true);
    const list = buildExportCommands(a);
    expect(list.map((c) => c.label)).toEqual([
      "Export album",
      "Check album for print",
      "Show exports",
      "Make a client proof",
      "Show the latest client proof",
      "Import client comments",
    ]);
    expect(list.every((c) => c.group === "Album")).toBe(true);
    for (const c of list) c.run();
    expect(a.exportAlbum).toHaveBeenCalledOnce();
    expect(a.checkAlbum).toHaveBeenCalledOnce();
    expect(a.showExports).toHaveBeenCalledOnce();
    expect(a.makeProof).toHaveBeenCalledOnce();
    expect(a.showProof).toHaveBeenCalledOnce();
    expect(a.importComments).toHaveBeenCalledOnce();
  });

  it("offer the next comment while some are open", () => {
    const a = actions(true, true);
    const next = buildExportCommands(a).find((c) => c.label === "Next client comment");
    next?.run();
    expect(a.nextComment).toHaveBeenCalledOnce();
  });
});
