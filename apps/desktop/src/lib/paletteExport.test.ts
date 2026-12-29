import { describe, expect, it, vi } from "vitest";
import { buildExportCommands, type ExportActions } from "./paletteExport";

const actions = (albumOpen: boolean, hasComments = false, sharing = false): ExportActions => ({
  albumOpen,
  exportAlbum: vi.fn(),
  checkAlbum: vi.fn(),
  showExports: vi.fn(),
  makeProof: vi.fn(),
  showProof: vi.fn(),
  importComments: vi.fn(),
  hasComments,
  nextComment: vi.fn(),
  sharing,
  shareProof: vi.fn(),
  stopShare: vi.fn(),
  makeCarousel: vi.fn(),
  makeContactSheet: vi.fn(),
});

describe("Export palette commands", () => {
  it("need an open album", () => {
    expect(buildExportCommands(actions(false))).toEqual([]);
  });

  it("export, check, show the files, make a proof, import comments, make a carousel and a sheet", () => {
    const a = actions(true);
    const list = buildExportCommands(a);
    expect(list.map((c) => c.label)).toEqual([
      "Export album",
      "Check album for print",
      "Show exports",
      "Make a client proof",
      "Show the latest client proof",
      "Import client comments",
      "Share the proof on this network",
      "Make a social carousel",
      "Make a contact sheet of the album",
    ]);
    expect(list.every((c) => c.group === "Album")).toBe(true);
    for (const c of list) c.run();
    expect(a.exportAlbum).toHaveBeenCalledOnce();
    expect(a.checkAlbum).toHaveBeenCalledOnce();
    expect(a.showExports).toHaveBeenCalledOnce();
    expect(a.makeProof).toHaveBeenCalledOnce();
    expect(a.showProof).toHaveBeenCalledOnce();
    expect(a.importComments).toHaveBeenCalledOnce();
    expect(a.shareProof).toHaveBeenCalledOnce();
    expect(a.makeCarousel).toHaveBeenCalledOnce();
    expect(a.makeContactSheet).toHaveBeenCalledOnce();
  });

  it("stop sharing while a proof is shared", () => {
    const a = actions(true, false, true);
    const labels = buildExportCommands(a).map((c) => c.label);
    expect(labels).not.toContain("Share the proof on this network");
    buildExportCommands(a)
      .find((c) => c.label === "Stop sharing the proof")
      ?.run();
    expect(a.stopShare).toHaveBeenCalledOnce();
  });

  it("offer the next comment while some are open", () => {
    const a = actions(true, true);
    const next = buildExportCommands(a).find((c) => c.label === "Next client comment");
    next?.run();
    expect(a.nextComment).toHaveBeenCalledOnce();
  });
});
