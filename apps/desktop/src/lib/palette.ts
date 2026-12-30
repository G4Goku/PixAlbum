import type { PageId } from "../store/ui";
import { PAGES } from "./pages";

export type PaletteGroup = "Photos" | "Album" | "Project" | "Go to" | "App";
export const PALETTE_GROUPS: readonly PaletteGroup[] = [
  "Photos",
  "Album",
  "Project",
  "Go to",
  "App",
];

export interface PaletteCommand {
  id: string;
  group: PaletteGroup;
  label: string;
  shortcut?: string;
  keywords?: string[];
  run: () => void;
}

export interface PaletteActions {
  goTo: (page: PageId) => void;
  openSettings: () => void;
  openHelp: () => void;
  /** The app menu is a narrow column of icons. */
  smallMenu: boolean;
  toggleMenu: () => void;
  openSample: () => void;
  openLogFolder: () => void;
  newProject: () => void;
  openProject: () => void;
  closeProject: () => void;
  openRecent: (path: string) => void;
  importPhotos: () => void;
  /** The open project's name, or null. */
  projectName: string | null;
  /** Recent projects whose folders still exist, newest first. */
  recent: readonly { name: string; path: string }[];
}

const RECENT_IN_PALETTE = 5;

/** Everything the command palette (Ctrl+K) can do. MCP tools will mirror these later. */
export function buildPaletteCommands(actions: PaletteActions): PaletteCommand[] {
  const project: PaletteCommand[] = [
    {
      id: "project.new",
      group: "Project",
      label: "New project",
      shortcut: "Mod+N",
      keywords: ["create", "event"],
      run: actions.newProject,
    },
    {
      id: "project.open",
      group: "Project",
      label: "Open project",
      shortcut: "Mod+O",
      keywords: ["pxa", "folder"],
      run: actions.openProject,
    },
    {
      id: "project.sample",
      group: "Project",
      label: "Open sample project",
      keywords: ["demo", "example", "try"],
      run: actions.openSample,
    },
    ...actions.recent
      .filter((r) => r.name !== actions.projectName)
      .slice(0, RECENT_IN_PALETTE)
      .map(
        (r, i): PaletteCommand => ({
          id: `project.recent.${i}`,
          group: "Project",
          label: `Open ${r.name}`,
          keywords: ["recent", r.path],
          run: () => actions.openRecent(r.path),
        }),
      ),
  ];
  if (actions.projectName) {
    project.unshift({
      id: "library.import",
      group: "Project",
      label: "Import photos",
      keywords: ["add", "folder", "card", "shoot"],
      run: actions.importPhotos,
    });
    project.push({
      id: "project.close",
      group: "Project",
      label: `Close ${actions.projectName}`,
      keywords: ["close project"],
      run: actions.closeProject,
    });
  }

  return [
    ...project,
    ...PAGES.map(
      (p): PaletteCommand => ({
        id: `go.${p.id}`,
        group: "Go to",
        label: p.label,
        shortcut: p.shortcut,
        keywords: [p.hint],
        run: () => actions.goTo(p.id),
      }),
    ),
    {
      id: "app.settings",
      group: "App",
      label: "Open settings",
      shortcut: "Mod+,",
      keywords: ["preferences", "density"],
      run: actions.openSettings,
    },
    {
      id: "app.help",
      group: "App",
      label: "Help and shortcuts",
      shortcut: "F1",
      keywords: ["keys", "keyboard", "about", "credits", "licences"],
      run: actions.openHelp,
    },
    {
      id: "app.menu",
      group: "App",
      label: actions.smallMenu ? "Show the full menu" : "Make the menu small",
      keywords: ["sidebar", "collapse", "expand", "icons", "room"],
      run: actions.toggleMenu,
    },
    {
      id: "app.logs",
      group: "App",
      label: "Open log folder",
      keywords: ["logs", "debug", "support"],
      run: actions.openLogFolder,
    },
  ];
}
