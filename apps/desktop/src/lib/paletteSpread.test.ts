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
  tab: "photos",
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
    front: fn(),
    back: fn(),
    showTab: vi.fn(),
    measure: fn(),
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
      "Show layers",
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
    expect(some.at(-2)).toBe("Show photos");
    const locked = labels(
      state({ selected: 1, grouped: true, allLocked: true, allHidden: true, canPasteStyle: true }),
    );
    expect(locked).toEqual(
      expect.arrayContaining(["Ungroup", "Unlock selection", "Show selection", "Paste style"]),
    );
  });
});
