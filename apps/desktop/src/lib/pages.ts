import type { LucideIcon } from "lucide-react";
import { Images, LayoutPanelLeft, Printer, Star } from "lucide-react";
import { PAGE_IDS, type PageId } from "../store/ui";

export interface PageInfo {
  id: PageId;
  label: string;
  /** One line under the label in the sidebar. */
  hint: string;
  icon: LucideIcon;
  /** `Mod` is Ctrl on Windows and ⌘ on macOS. */
  shortcut: string;
  heading: string;
  body: string;
  action: string;
  actionNote: string;
}

export const PAGES: readonly PageInfo[] = [
  {
    id: "library",
    label: "Library",
    hint: "Import and browse",
    icon: Images,
    shortcut: "Mod+1",
    heading: "Start with a shoot",
    body: "Import a folder of photos to browse, rate and compare them. PixAlbum only reads your originals. It never changes or moves them.",
    action: "Import photos",
    actionNote: "Import arrives in the next build.",
  },
  {
    id: "cull",
    label: "Cull",
    hint: "Choose the best",
    icon: Star,
    shortcut: "Mod+2",
    heading: "Pick the keepers",
    body: "Open a project and PixAlbum checks every photo for soft focus, exposure, noise and near-duplicates. Cull shows its suggestions in groups: reject a group in one go, or pick the best-scored photos. Nothing is marked until you say so.",
    action: "Go to the Library",
    actionNote: "P picks, X rejects, 0–5 rate, Space opens a photo.",
  },
  {
    id: "design",
    label: "Design",
    hint: "Lay out spreads",
    icon: LayoutPanelLeft,
    shortcut: "Mod+3",
    heading: "Design the album",
    body: "Build spreads by hand from event templates, or let Auto Build draft the whole album from your picks and refine it from there.",
    action: "New album",
    actionNote: "Open a project first.",
  },
  {
    id: "export",
    label: "Export",
    hint: "Print-ready files",
    icon: Printer,
    shortcut: "Mod+4",
    heading: "Send it to print",
    body: "Export every spread at original quality with your lab's sheet size, bleed and colour profile, plus a report of each photo's print resolution.",
    action: "Export album",
    actionNote: "Needs an album to export.",
  },
];

export function pageById(id: PageId): PageInfo {
  return PAGES.find((p) => p.id === id) ?? (PAGES[0] as PageInfo);
}

// Keep the page list and the store's workflow order in step.
if (PAGES.map((p) => p.id).join() !== PAGE_IDS.join()) {
  throw new Error("PAGES and PAGE_IDS are out of order");
}
