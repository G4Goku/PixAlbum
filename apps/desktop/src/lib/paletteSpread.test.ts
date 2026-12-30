import { describe, expect, it, vi } from "vitest";
import { buildSpreadCommands, type SpreadActions, type SpreadState } from "./paletteSpread";

const state = (over: Partial<SpreadState> = {}): SpreadState => ({
  selected: 0,
  canGroup: false,
  grouped: false,
  allLocked: false,
  allHidden: false,
  canPaste: false,
  canPasteStyle: false,
  canResetAdjust: false,
  tab: "photos",
  right: "arrange",
  canSaveLayout: false,
  projectLooks: [],
  proof: { on: false, marks: true, paper: false },
  panels: { left: true, right: true, strip: true },
  full: false,
  canCompare: false,
  ...over,
});

function actions(): SpreadActions {
  const fn = () => vi.fn();
  return {
    tool: vi.fn(),
    selectAll: fn(),
    copy: fn(),
    cut: fn(),
    paste: fn(),
    duplicate: fn(),
    remove: fn(),
    group: fn(),
    ungroup: fn(),
    lock: fn(),
    hide: fn(),
    copyStyle: fn(),
    pasteStyle: fn(),
    resetAdjust: fn(),
    importLook: fn(),
    addFonts: fn(),
    removeLook: vi.fn(),
    front: fn(),
    back: fn(),
    showTab: vi.fn(),
    showRight: vi.fn(),
    saveLayout: fn(),
    measure: fn(),
    proof: fn(),
    proofMarks: vi.fn(),
    proofPaper: vi.fn(),
    fullScreen: fn(),
    fit: fn(),
    actualSize: fn(),
    allPanels: fn(),
    panel: vi.fn(),
    compare: fn(),
  };
}

const labels = (s: SpreadState) => buildSpreadCommands(s, actions()).map((c) => c.label);

describe("spread palette commands", () => {
  it("offers the tools, select all and the layers with nothing selected", () => {
    expect(labels(state())).toEqual([
      "Add a photo frame",
      "Add text",
      "Add a rectangle",
      "Add an ellipse",
      "Add a line",
      "Select all elements",
      "Import a look",
      "Add fonts",
      "Show layers",
      "Show ornaments",
      "Show layouts",
      "Show client comments",
      "Full screen",
      "Hide all panels",
      "Hide the left panel",
      "Hide the right panel",
      "Hide the spread strip",
      "Fit the spread",
      "Actual size",
      "Proof colours for the export profile",
      "Measure canvas dragging",
    ]);
    const a = actions();
    const text = buildSpreadCommands(state(), a).find((c) => c.id === "spread.tool.text");
    text?.run();
    expect(a.tool).toHaveBeenCalledWith("text");
    expect(text?.shortcut).toBe("T");
  });

  it("offers what the selection allows", () => {
    const some = labels(state({ selected: 2, canGroup: true, canPaste: true, tab: "layers" }));
    expect(some).toContain("Paste");
    expect(some).toContain("Group selection");
    expect(some).not.toContain("Ungroup");
    expect(some).not.toContain("Paste style");
    expect(some).toContain("Lock selection");
    expect(some).toContain("Hide selection");
    expect(some.slice(-13)).toEqual([
      "Show photos",
      "Show ornaments",
      "Show layouts",
      "Show client comments",
      "Full screen",
      "Hide all panels",
      "Hide the left panel",
      "Hide the right panel",
      "Hide the spread strip",
      "Fit the spread",
      "Actual size",
      "Proof colours for the export profile",
      "Measure canvas dragging",
    ]);
    const ornaments = labels(state({ tab: "ornaments" }));
    expect(ornaments).toContain("Show photos");
    expect(ornaments).not.toContain("Show ornaments");
    const locked = labels(
      state({ selected: 1, grouped: true, allLocked: true, allHidden: true, canPasteStyle: true }),
    );
    expect(locked).toEqual(
      expect.arrayContaining(["Ungroup", "Unlock selection", "Show selection", "Paste style"]),
    );
  });

  it("proofs, and while proofing switches the marks and the paper", () => {
    const a = actions();
    buildSpreadCommands(state(), a)
      .find((c) => c.id === "spread.proof")
      ?.run();
    expect(a.proof).toHaveBeenCalled();
    expect(labels(state())).not.toContain("Simulate the paper's white");
    const on = state({ proof: { on: true, marks: true, paper: false } });
    const cmds = buildSpreadCommands(on, a);
    expect(cmds.find((c) => c.id === "spread.proof")?.label).toBe("Stop proofing");
    expect(cmds.find((c) => c.id === "spread.proof")?.shortcut).toBe("Mod+Shift+Y");
    cmds.find((c) => c.label === "Hide the out-of-gamut marks")?.run();
    expect(a.proofMarks).toHaveBeenCalledWith(false);
    cmds.find((c) => c.label === "Simulate the paper's white")?.run();
    expect(a.proofPaper).toHaveBeenCalledWith(true);
  });

  it("names the panels by what the command does", () => {
    const a = actions();
    const panels = { left: false, right: true, strip: false };
    const cmds = buildSpreadCommands(state({ full: true, panels }), a);
    const names = cmds.map((c) => c.label);
    expect(names).toEqual(
      expect.arrayContaining(["Leave full screen", "Hide all panels", "Show the left panel"]),
    );
    cmds.find((c) => c.label === "Hide the right panel")?.run();
    expect(a.panel).toHaveBeenCalledWith("right");
    const hidden = { left: false, right: false, strip: false };
    expect(labels(state({ panels: hidden }))).toContain("Show the panels");
  });

  it("compares with the proof only once the spread was proofed", () => {
    expect(labels(state())).not.toContain("Compare spread with the proof");
    const a = actions();
    buildSpreadCommands(state({ canCompare: true }), a)
      .find((c) => c.label === "Compare spread with the proof")
      ?.run();
    expect(a.compare).toHaveBeenCalled();
  });

  it("resets photo adjustments only when a selected photo has some", () => {
    expect(labels(state({ selected: 1 }))).not.toContain("Reset photo adjustments");
    const a = actions();
    const cmds = buildSpreadCommands(state({ selected: 1, canResetAdjust: true }), a);
    cmds.find((c) => c.label === "Reset photo adjustments")?.run();
    expect(a.resetAdjust).toHaveBeenCalled();
    cmds.find((c) => c.label === "Import a look")?.run();
    expect(a.importLook).toHaveBeenCalled();
  });

  it("removes each of the project's own looks by name", () => {
    expect(labels(state()).some((l) => l.startsWith("Remove the look"))).toBe(false);
    const a = actions();
    const projectLooks = [
      { id: "night", name: "Night" },
      { id: "portra", name: "Portra 400" },
    ];
    const cmds = buildSpreadCommands(state({ projectLooks }), a);
    const names = cmds.map((c) => c.label);
    expect(names).toEqual(
      expect.arrayContaining(["Remove the look Night", "Remove the look Portra 400"]),
    );
    cmds.find((c) => c.label === "Remove the look Portra 400")?.run();
    expect(a.removeLook).toHaveBeenCalledWith("portra");
  });

  it("switches the right panel, and saves a layout when the spread has photo frames", () => {
    const a = actions();
    const cmds = buildSpreadCommands(state({ right: "layouts", canSaveLayout: true }), a);
    const names = cmds.map((c) => c.label);
    expect(names).toContain("Show arrange tools");
    expect(names).not.toContain("Show layouts");
    cmds.find((c) => c.id === "spread.saveLayout")?.run();
    expect(a.saveLayout).toHaveBeenCalled();
    cmds.find((c) => c.id === "spread.arrange")?.run();
    expect(a.showRight).toHaveBeenCalledWith("arrange");
    expect(labels(state())).not.toContain("Save spread as layout");
  });
});
