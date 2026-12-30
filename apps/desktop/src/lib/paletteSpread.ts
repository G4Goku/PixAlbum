import type { Panel } from "../store/panels";
import type { DrawTool } from "./editor/create";
import type { PaletteCommand } from "./palette";

/** What the open spread allows now. */
export interface SpreadState {
  /** Selected elements. */
  selected: number;
  canGroup: boolean;
  /** Some selected element is in a group. */
  grouped: boolean;
  allLocked: boolean;
  allHidden: boolean;
  canPaste: boolean;
  canPasteStyle: boolean;
  /** Some selected, unlocked photo has adjustments. */
  canResetAdjust: boolean;
  /** What the panel left of the canvas lists. */
  tab: "photos" | "ornaments" | "layers";
  /** What the panel right of the canvas shows. */
  right: "arrange" | "layouts" | "comments";
  /** The spread has unlocked photo frames to keep as a layout. */
  canSaveLayout: boolean;
  /** The project's own looks, each with a command to remove it. */
  projectLooks: { id: string; name: string }[];
  /** The soft-proof shows, with its marks, simulating the paper. */
  proof: { on: boolean; marks: boolean; paper: boolean };
  /** The panels around the canvas that show, and full screen. */
  panels: Record<Panel, boolean>;
  full: boolean;
  /** The spread was in a client proof, so it can be compared with it. */
  canCompare: boolean;
}

export interface SpreadActions {
  tool: (tool: DrawTool) => void;
  selectAll: () => void;
  copy: () => void;
  cut: () => void;
  paste: () => void;
  duplicate: () => void;
  remove: () => void;
  group: () => void;
  ungroup: () => void;
  lock: () => void;
  hide: () => void;
  copyStyle: () => void;
  pasteStyle: () => void;
  resetAdjust: () => void;
  /** Asks for a .cube file and adds it to the project's looks. */
  importLook: () => void;
  /** Asks for font files and adds them to the user's own. */
  addFonts: () => void;
  /** Removes look `id` from the project (refused while a photo uses it). */
  removeLook: (id: string) => void;
  front: () => void;
  back: () => void;
  showTab: (tab: "photos" | "ornaments" | "layers") => void;
  showRight: (tab: "arrange" | "layouts" | "comments") => void;
  saveLayout: () => void;
  /** The canvas bench. */
  measure: () => void;
  proof: () => void;
  proofMarks: (on: boolean) => void;
  proofPaper: (on: boolean) => void;
  fullScreen: () => void;
  /** Fits the spread to the canvas. */
  fit: () => void;
  actualSize: () => void;
  /** Hides every panel, or brings them back. */
  allPanels: () => void;
  panel: (panel: Panel) => void;
  /** Shows the spread as the client saw it beside the spread now. */
  compare: () => void;
}

type MakeCommand = (
  id: string,
  label: string,
  run: () => void,
  shortcut?: string,
  keywords?: string[],
) => PaletteCommand;

const TOOLS: { tool: DrawTool; label: string; key: string; keywords: string[] }[] = [
  { tool: "frame", label: "Add a photo frame", key: "K", keywords: ["image", "picture"] },
  { tool: "text", label: "Add text", key: "T", keywords: ["caption", "title", "words"] },
  { tool: "rect", label: "Add a rectangle", key: "R", keywords: ["shape", "box"] },
  { tool: "ellipse", label: "Add an ellipse", key: "E", keywords: ["shape", "circle"] },
  { tool: "line", label: "Add a line", key: "L", keywords: ["shape", "rule"] },
];

const PANELS: { panel: Panel; name: string }[] = [
  { panel: "left", name: "the left panel" },
  { panel: "right", name: "the right panel" },
  { panel: "strip", name: "the spread strip" },
];

/** Full screen, the panels around the canvas and the zoom. */
function roomCommands(s: SpreadState, a: SpreadActions, cmd: MakeCommand): PaletteCommand[] {
  const room = ["room", "collapse", "expand", "sidebar", "view"];
  const any = PANELS.some(({ panel }) => s.panels[panel]);
  return [
    cmd("full", s.full ? "Leave full screen" : "Full screen", a.fullScreen, "F", [
      "fullscreen",
      "maximize",
      "f11",
    ]),
    cmd("panels", any ? "Hide all panels" : "Show the panels", a.allPanels, "Tab", room),
    ...PANELS.map(({ panel, name }) =>
      cmd(
        `panel.${panel}`,
        `${s.panels[panel] ? "Hide" : "Show"} ${name}`,
        () => a.panel(panel),
        undefined,
        room,
      ),
    ),
    cmd("fit", "Fit the spread", a.fit, "Mod+0", ["zoom", "whole", "view"]),
    cmd("actual", "Actual size", a.actualSize, "Mod+1", ["zoom", "100", "view"]),
  ];
}

/** The palette's commands for the spread open in the editor, in the Album group. */
export function buildSpreadCommands(s: SpreadState, a: SpreadActions): PaletteCommand[] {
  const cmd: MakeCommand = (id, label, run, shortcut, keywords) => ({
    id: `spread.${id}`,
    group: "Album",
    label,
    run,
    shortcut,
    keywords,
  });

  const commands = TOOLS.map(({ tool, label, key, keywords }) =>
    cmd(`tool.${tool}`, label, () => a.tool(tool), key, keywords),
  );
  commands.push(cmd("selectAll", "Select all elements", a.selectAll, "Mod+A"));
  commands.push(
    cmd("importLook", "Import a look", a.importLook, undefined, ["cube", "lut", "grade"]),
  );
  commands.push(
    cmd("addFonts", "Add fonts", a.addFonts, undefined, ["ttf", "otf", "typeface", "import"]),
  );
  for (const look of s.projectLooks) {
    commands.push(
      cmd(
        `removeLook.${look.id}`,
        `Remove the look ${look.name}`,
        () => a.removeLook(look.id),
        undefined,
        ["cube", "lut", "delete"],
      ),
    );
  }
  if (s.canPaste) commands.push(cmd("paste", "Paste", a.paste, "Mod+V"));
  if (s.selected > 0) {
    commands.push(
      cmd("copy", "Copy selection", a.copy, "Mod+C"),
      cmd("cut", "Cut selection", a.cut, "Mod+X"),
      cmd("duplicate", "Duplicate selection", a.duplicate, "Mod+D"),
      cmd("delete", "Delete selection", a.remove, "Delete", ["remove"]),
      cmd("copyStyle", "Copy style", a.copyStyle, "Mod+Alt+C", ["format", "look"]),
    );
    if (s.canPasteStyle) {
      commands.push(cmd("pasteStyle", "Paste style", a.pasteStyle, "Mod+Alt+V", ["format"]));
    }
    if (s.canResetAdjust) {
      commands.push(
        cmd("resetAdjust", "Reset photo adjustments", a.resetAdjust, undefined, [
          "exposure",
          "colour",
          "black and white",
        ]),
      );
    }
    if (s.canGroup) commands.push(cmd("group", "Group selection", a.group, "Mod+G"));
    if (s.grouped) commands.push(cmd("ungroup", "Ungroup", a.ungroup, "Mod+Shift+G"));
    commands.push(
      cmd("lock", s.allLocked ? "Unlock selection" : "Lock selection", a.lock, "Mod+Shift+L"),
      cmd("hide", s.allHidden ? "Show selection" : "Hide selection", a.hide, "Mod+Shift+H"),
      cmd("front", "Bring to front", a.front, "Mod+]", ["order", "arrange"]),
      cmd("back", "Send to back", a.back, "Mod+[", ["order", "arrange"]),
    );
  }
  commands.push(
    s.tab === "photos"
      ? cmd("layers", "Show layers", () => a.showTab("layers"), undefined, ["stack", "order"])
      : cmd("photos", "Show photos", () => a.showTab("photos"), undefined, ["place"]),
    ...(s.tab === "ornaments"
      ? []
      : [
          cmd("ornaments", "Show ornaments", () => a.showTab("ornaments"), undefined, [
            "mandala",
            "floral",
            "film",
            "gold",
            "foil",
          ]),
        ]),
    s.right === "arrange"
      ? cmd("layouts", "Show layouts", () => a.showRight("layouts"), undefined, [
          "template",
          "suggest",
        ])
      : cmd("arrange", "Show arrange tools", () => a.showRight("arrange"), undefined, [
          "align",
          "style",
        ]),
    ...(s.right === "comments"
      ? []
      : [
          cmd("comments", "Show client comments", () => a.showRight("comments"), undefined, [
            "proof",
            "feedback",
            "pins",
          ]),
        ]),
  );
  commands.push(...roomCommands(s, a, cmd));
  const { proof } = s;
  commands.push(
    cmd(
      "proof",
      proof.on ? "Stop proofing" : "Proof colours for the export profile",
      a.proof,
      "Mod+Shift+Y",
      ["soft proof", "icc", "lab", "gamut", "print"],
    ),
  );
  if (proof.on) {
    commands.push(
      cmd(
        "proofMarks",
        proof.marks ? "Hide the out-of-gamut marks" : "Mark colours the lab can't print",
        () => a.proofMarks(!proof.marks),
        undefined,
        ["gamut", "proof"],
      ),
      cmd(
        "proofPaper",
        proof.paper ? "Stop simulating the paper" : "Simulate the paper's white",
        () => a.proofPaper(!proof.paper),
        undefined,
        ["paper white", "absolute", "proof"],
      ),
    );
  }
  if (s.canCompare) {
    commands.push(
      cmd("compare", "Compare spread with the proof", a.compare, undefined, [
        "client",
        "then",
        "now",
        "version",
        "before",
      ]),
    );
  }
  if (s.canSaveLayout) {
    commands.push(
      cmd("saveLayout", "Save spread as layout", a.saveLayout, undefined, ["template"]),
    );
  }
  commands.push(
    cmd("measure", "Measure canvas dragging", a.measure, undefined, [
      "bench",
      "performance",
      "speed",
      "fps",
    ]),
  );
  return commands;
}
