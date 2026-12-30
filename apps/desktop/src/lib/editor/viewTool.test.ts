import { describe, expect, it } from "vitest";
import { isDrawTool, type Tool } from "./create";
import { type HeldKeys, viewTool } from "./viewTool";

const held = (over: Partial<HeldKeys> = {}): HeldKeys => ({
  space: false,
  ctrl: false,
  alt: false,
  ...over,
});

describe("view tools", () => {
  it("come from the tool picked", () => {
    expect(viewTool("hand", held())).toBe("hand");
    expect(viewTool("zoom", held())).toBe("zoomIn");
    expect(viewTool("zoom", held({ alt: true }))).toBe("zoomOut");
    for (const tool of ["select", "frame", "text", "rect", "ellipse", "line"] as Tool[]) {
      expect(viewTool(tool, held()), tool).toBeNull();
      expect(viewTool(tool, held({ ctrl: true })), tool).toBeNull();
      expect(viewTool(tool, held({ alt: true })), tool).toBeNull();
    }
  });

  it("are lent by the held keys, whatever the tool", () => {
    for (const tool of ["select", "text", "hand", "zoom"] as Tool[]) {
      expect(viewTool(tool, held({ space: true })), tool).toBe("hand");
      expect(viewTool(tool, held({ space: true, ctrl: true })), tool).toBe("zoomIn");
      expect(viewTool(tool, held({ space: true, ctrl: true, alt: true })), tool).toBe("zoomOut");
      expect(viewTool(tool, held({ space: true, alt: true })), tool).toBe("zoomOut");
    }
  });

  it("never draw", () => {
    expect(["select", "hand", "zoom"].some((t) => isDrawTool(t as Tool))).toBe(false);
    expect(isDrawTool("frame")).toBe(true);
  });
});
