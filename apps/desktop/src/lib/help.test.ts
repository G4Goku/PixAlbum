import { readFileSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";
import { TOOLS } from "../pages/design/editor/ToolRail";
import { REQUIRED_CREDITS, SHORTCUT_SECTIONS } from "./help";
import { PAGES } from "./pages";
import { buildPaletteCommands } from "./palette";

const section = (title: string) => {
  const found = SHORTCUT_SECTIONS.find((s) => s.title === title);
  if (!found) throw new Error(`no section ${title}`);
  return found.rows.flatMap((r) => r.keys);
};

describe("help", () => {
  it("lists every app-wide shortcut the palette shows", () => {
    const fn = vi.fn();
    const commands = buildPaletteCommands({
      goTo: fn,
      openSettings: fn,
      openHelp: fn,
      smallMenu: false,
      toggleMenu: fn,
      openSample: fn,
      openLogFolder: fn,
      newProject: fn,
      openProject: fn,
      closeProject: fn,
      openRecent: fn,
      importPhotos: fn,
      projectName: null,
      recent: [],
    });
    const everywhere = section("Everywhere");
    const shortcuts = [
      ...commands.flatMap((c) => (c.shortcut && c.group !== "Go to" ? [c.shortcut] : [])),
    ];
    // The four pages share one row, Mod+1–4.
    expect(PAGES.map((p) => p.shortcut)).toEqual(["Mod+1", "Mod+2", "Mod+3", "Mod+4"]);
    expect(everywhere).toContain("Mod+1–4");
    for (const s of shortcuts) expect(everywhere, s).toContain(s);
  });

  it("lists every tool of the spread editor", () => {
    const editor = section("Spread editor");
    for (const tool of TOOLS) expect(editor.join(" "), tool.name).toContain(tool.key);
  });

  it("repeats no key within a section", () => {
    for (const s of SHORTCUT_SECTIONS) {
      const keys = s.rows.flatMap((r) => r.keys);
      expect(new Set(keys).size, s.title).toBe(keys.length);
    }
  });

  it("shows the credits the licences ask for, word for word", () => {
    const licences = readFileSync(
      new URL("../../../../docs/architecture/licenses.md", import.meta.url),
      "utf8",
    );
    for (const line of REQUIRED_CREDITS) expect(licences).toContain(`"${line}"`);
  });
});
