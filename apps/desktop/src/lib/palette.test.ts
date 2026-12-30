import { describe, expect, it, vi } from "vitest";
import { buildPaletteCommands, type PaletteActions } from "./palette";

const actions = (overrides: Partial<PaletteActions> = {}): PaletteActions => ({
  goTo: vi.fn(),
  openSettings: vi.fn(),
  openHelp: vi.fn(),
  smallMenu: false,
  toggleMenu: vi.fn(),
  openSample: vi.fn(),
  openLogFolder: vi.fn(),
  newProject: vi.fn(),
  openProject: vi.fn(),
  closeProject: vi.fn(),
  openRecent: vi.fn(),
  importPhotos: vi.fn(),
  projectName: null,
  recent: [],
  ...overrides,
});

describe("command palette", () => {
  it("has one go-to command per workflow page and unique ids", () => {
    const cmds = buildPaletteCommands(
      actions({
        projectName: "Haldi",
        recent: [
          { name: "Haldi", path: "D:/p/Haldi.pxa" },
          { name: "Reception", path: "D:/p/Reception.pxa" },
        ],
      }),
    );
    const ids = cmds.map((c) => c.id);
    expect(new Set(ids).size).toBe(ids.length);
    expect(ids.filter((id) => id.startsWith("go."))).toEqual([
      "go.library",
      "go.cull",
      "go.design",
      "go.export",
    ]);
  });

  it("runs the matching action", () => {
    const a = actions();
    const cmds = buildPaletteCommands(a);
    cmds.find((c) => c.id === "go.design")?.run();
    cmds.find((c) => c.id === "app.logs")?.run();
    cmds.find((c) => c.id === "project.new")?.run();
    expect(a.goTo).toHaveBeenCalledWith("design");
    expect(a.openLogFolder).toHaveBeenCalledOnce();
    expect(a.newProject).toHaveBeenCalledOnce();
  });

  it("offers close only with a project open, and skips the open one in recents", () => {
    expect(buildPaletteCommands(actions()).some((c) => c.id === "project.close")).toBe(false);

    const a = actions({
      projectName: "Haldi",
      recent: [
        { name: "Haldi", path: "D:/p/Haldi.pxa" },
        { name: "Reception", path: "D:/p/Reception.pxa" },
      ],
    });
    const cmds = buildPaletteCommands(a);
    expect(cmds.find((c) => c.id === "project.close")?.label).toBe("Close Haldi");
    const recent = cmds.filter((c) => c.id.startsWith("project.recent."));
    expect(recent.map((c) => c.label)).toEqual(["Open Reception"]);
    recent[0]?.run();
    expect(a.openRecent).toHaveBeenCalledWith("D:/p/Reception.pxa");
  });
});

describe("import command", () => {
  it("is offered first, and only with a project open", () => {
    expect(buildPaletteCommands(actions()).some((c) => c.id === "library.import")).toBe(false);

    const a = actions({ projectName: "Haldi" });
    const cmds = buildPaletteCommands(a);
    expect(cmds[0]?.id).toBe("library.import");
    cmds[0]?.run();
    expect(a.importPhotos).toHaveBeenCalledOnce();
  });
});
