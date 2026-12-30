import { isNeutral } from "@pixalbum/renderer";
import { useMemo } from "react";
import { perfNote } from "../../../lib/app";
import { adjustable, withAdjust } from "../../../lib/editor/adjust";
import type { DrawTool } from "../../../lib/editor/create";
import { grouped } from "../../../lib/editor/layers";
import { layoutFrames } from "../../../lib/layouts";
import type { PaletteCommand } from "../../../lib/palette";
import { buildSpreadCommands } from "../../../lib/paletteSpread";
import { useAlbum } from "../../../store/album";
import { measureCanvas } from "../../../store/canvasBench";
import {
  copySelected,
  copyStyle,
  cutSelected,
  pasteElements,
  pasteStyle,
  useClipboard,
} from "../../../store/clipboard";
import { useComments } from "../../../store/comments";
import { actualSize, useEditor } from "../../../store/editor";
import {
  deleteSelected,
  duplicateSelected,
  restackSelected,
  selectAll,
  useElements,
} from "../../../store/elements";
import { useFonts } from "../../../store/fonts";
import {
  groupSelected,
  type PanelTab,
  toggleFlag,
  ungroupSelected,
  useLayers,
} from "../../../store/layers";
import { saveLayout, useLayouts } from "../../../store/layouts";
import { useLooks } from "../../../store/looks";
import { type Panel, usePanels, useShownPanels } from "../../../store/panels";
import { useProof } from "../../../store/proof";
import { changeSelected } from "../../../store/style";
import { compareWidth } from "./CompareDialog";

const ACTIONS = {
  tool: (tool: DrawTool) => useElements.getState().setTool(tool),
  selectAll,
  copy: () => void copySelected(),
  cut: () => void cutSelected(),
  paste: () => void pasteElements(),
  duplicate: () => void duplicateSelected(),
  remove: () => void deleteSelected(),
  group: () => void groupSelected(),
  ungroup: () => void ungroupSelected(),
  lock: () => void toggleFlag("locked"),
  hide: () => void toggleFlag("hidden"),
  copyStyle: () => void copyStyle(),
  pasteStyle: () => void pasteStyle(),
  resetAdjust: () => void changeSelected(withAdjust(null), "Reset the adjustments"),
  importLook: () => void useLooks.getState().importLook(),
  addFonts: () => void useFonts.getState().add(),
  removeLook: (id: string) => void useLooks.getState().removeLook(id),
  front: () => void restackSelected("front"),
  back: () => void restackSelected("back"),
  showTab: (tab: PanelTab) => useLayers.getState().setTab(tab),
  showRight: (tab: "arrange" | "layouts" | "comments") => useLayouts.getState().setTab(tab),
  saveLayout: () => void saveLayout(),
  measure: () => void measureCanvas(useAlbum.getState().say, perfNote),
  proof: () => useProof.getState().toggle(),
  proofMarks: (on: boolean) => useProof.getState().setMarks(on),
  proofPaper: (on: boolean) => useProof.getState().setPaper(on),
  fullScreen: () => usePanels.getState().setFull(!usePanels.getState().full),
  fit: () => useEditor.getState().setView(null),
  actualSize,
  allPanels: () => usePanels.getState().toggleAll(),
  panel: (panel: Panel) => usePanels.getState().toggle(panel),
  compare: () => {
    const spread = useEditor.getState().spreadId;
    if (spread === null) return;
    useLayouts.getState().setTab("comments");
    void useComments.getState().openCompare(spread, compareWidth());
  },
};

/** The palette's commands for the spread open in the editor; none elsewhere. */
export function useSpreadCommands(onDesign: boolean): PaletteCommand[] {
  const view = useAlbum((s) => s.view);
  const spreadId = useEditor((s) => s.spreadId);
  const selection = useElements((s) => s.selection);
  const copied = useClipboard((s) => s.elements.length > 0);
  const look = useClipboard((s) => s.look !== null);
  const tab = useLayers((s) => s.tab);
  const right = useLayouts((s) => s.tab);
  const projectLooks = useLooks((s) => s.project);
  const proofOn = useProof((s) => s.on);
  const marks = useProof((s) => s.marks);
  const paper = useProof((s) => s.paper);
  const panels = useShownPanels();
  const full = usePanels((s) => s.full);
  const canCompare = useComments(
    (s) => spreadId !== null && (s.pages.get(spreadId)?.proofed ?? 0) > 0,
  );
  return useMemo(() => {
    const cover = view?.album.cover?.spread;
    const spread =
      view?.album.spreads.find((s) => s.id === spreadId) ??
      (cover?.id === spreadId ? cover : undefined);
    if (!onDesign || !spread) return [];
    const ids = new Set(selection);
    const chosen = spread.elements.filter((e) => ids.has(e.id));
    return buildSpreadCommands(
      {
        selected: chosen.length,
        canGroup: grouped(spread.elements, selection) !== null,
        grouped: chosen.some((e) => e.group !== null),
        allLocked: chosen.length > 0 && chosen.every((e) => e.locked),
        allHidden: chosen.length > 0 && chosen.every((e) => e.hidden),
        canPaste: copied,
        canPasteStyle: look && chosen.some((e) => !e.locked),
        canResetAdjust: chosen.some((e) => adjustable(e) && !e.locked && !isNeutral(e.adjust)),
        tab,
        right,
        canSaveLayout: layoutFrames(spread.elements).length > 0,
        projectLooks,
        proof: { on: proofOn, marks, paper },
        panels,
        full,
        canCompare,
      },
      ACTIONS,
    );
  }, [
    onDesign,
    view,
    spreadId,
    selection,
    copied,
    look,
    tab,
    right,
    projectLooks,
    proofOn,
    marks,
    paper,
    panels,
    full,
    canCompare,
  ]);
}
