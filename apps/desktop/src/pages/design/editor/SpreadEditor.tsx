import type { AlbumView_Serialize as AlbumView } from "@pixalbum/bindings";
import type { CanvasKit } from "canvaskit-wasm";
import {
  ChevronLeft,
  ChevronRight,
  LayoutGrid,
  Maximize,
  Minimize,
  Minus,
  Plus,
  Printer,
  Ruler,
} from "lucide-react";
import { type ReactNode, useEffect, useMemo, useState } from "react";
import { errorMessage } from "../../../lib/app";
import { loadCanvasKit } from "../../../lib/canvaskit";
import { shownAlbum } from "../../../lib/cover";
import { zoomPercent } from "../../../lib/editor/viewport";
import { shortcutKeys } from "../../../lib/shortcuts";
import { useAlbum } from "../../../store/album";
import { stepIds, stepSpread, useEditor, useShownView, zoomStep } from "../../../store/editor";
import { usePanels, useShownPanels } from "../../../store/panels";
import { followPhotoList, usePhotoList } from "../../../store/photoList";
import { useProject } from "../../../store/project";
import { useProof } from "../../../store/proof";
import { SaveState, UndoRedo } from "../AlbumEditor";
import { EditorStage } from "./EditorStage";
import { LeftPanel } from "./LeftPanel";
import { PanelHandle } from "./PanelHandle";
import { PhotoDragGhost } from "./PhotoDragGhost";
import { ProofBar } from "./ProofBar";
import { RightPanel } from "./RightPanel";
import { SpreadStrip } from "./SpreadStrip";

const NO_ELEMENTS: never[] = [];

const ICON_BUTTON =
  "rounded-lg p-2 text-mist hover:bg-raised hover:text-ink disabled:cursor-not-allowed disabled:opacity-40";

/** One spread of the open album, on a canvas drawn the way it prints, with the strip below. */
export function SpreadEditor({ view, spreadId }: { view: AlbumView; spreadId: number }) {
  const engine = useCanvasKit();
  // The cover shows as its own album of one spread, on the cover's sheet.
  const shown = useMemo(() => shownAlbum(view, spreadId), [view, spreadId]);
  const { album, index } = shown;
  const spread = album.spreads[index];
  const panels = useShownPanels();
  usePhotosFollowed();

  return (
    <section aria-labelledby="page-title" className="relative flex h-full flex-col">
      <EditorBar view={view} index={index} spreadId={spreadId} cover={shown.cover} />
      <ProofBar cover={shown.cover} />
      {engine.ck && index >= 0 ? (
        <>
          <div className="flex min-h-0 flex-1">
            <Shown when={panels.left}>
              <LeftPanel album={view.album} elements={spread?.elements ?? NO_ELEMENTS} />
            </Shown>
            <div className="relative flex min-w-0 flex-1">
              <EditorStage ck={engine.ck} album={album} index={index} />
              <PanelHandle panel="left" />
              <PanelHandle panel="right" />
              <PanelHandle panel="strip" />
            </div>
            <Shown when={panels.right}>
              <RightPanel
                preset={album.preset}
                spread={spread}
                elements={spread?.elements ?? NO_ELEMENTS}
                cover={shown.cover ? view : null}
              />
            </Shown>
          </div>
          <Shown when={panels.strip}>
            <SpreadStrip ck={engine.ck} view={view} spreadId={spreadId} />
          </Shown>
          <PhotoDragGhost />
        </>
      ) : (
        <p className="flex flex-1 items-center justify-center px-8 text-center text-dim text-sm">
          {engine.error ? `The editor could not start: ${engine.error}` : "Starting the editor…"}
        </p>
      )}
    </section>
  );
}

/** A panel, or its place kept while hidden: it stays mounted, with its scroll and thumbnails. */
function Shown({ when, children }: { when: boolean; children: ReactNode }) {
  return <div className={when ? "contents" : "hidden"}>{children}</div>;
}

/** The Photos panel's list, loaded with the editor and kept current while it is open. */
function usePhotosFollowed(): void {
  const project = useProject((s) => s.current?.path);
  useEffect(() => {
    if (!project) return;
    void usePhotoList.getState().load();
    let stop: (() => void) | null = null;
    let live = true;
    void followPhotoList().then((s) => {
      if (live) stop = s;
      else s();
    });
    return () => {
      live = false;
      stop?.();
    };
  }, [project]);
}

/** CanvasKit, loaded on first use. */
function useCanvasKit(): { ck: CanvasKit | null; error: string | null } {
  const [state, setState] = useState<{ ck: CanvasKit | null; error: string | null }>({
    ck: null,
    error: null,
  });
  useEffect(() => {
    let live = true;
    loadCanvasKit().then(
      (ck) => live && setState({ ck, error: null }),
      (err: unknown) => live && setState({ ck: null, error: errorMessage(err) }),
    );
    return () => {
      live = false;
    };
  }, []);
  return state;
}

function EditorBar({
  view,
  index,
  spreadId,
  cover,
}: {
  view: AlbumView;
  index: number;
  spreadId: number;
  cover: boolean;
}) {
  const { album, undo, redo } = view;
  const ids = stepIds();
  const at = ids.indexOf(spreadId);
  const closeSpread = useEditor((s) => s.closeSpread);
  const guides = useEditor((s) => s.guides);
  const toggleGuides = useEditor((s) => s.toggleGuides);
  const proofing = useProof((s) => s.on);
  const toggleProof = useProof((s) => s.toggle);
  const full = usePanels((s) => s.full);
  const setFull = usePanels((s) => s.setFull);
  const mod = shortcutKeys("Mod")[0];
  const count = album.spreads.length;

  return (
    <header
      data-editor-bar=""
      className={`flex shrink-0 items-center gap-2 border-line border-b px-4 ${full ? "h-10" : "h-14"}`}
    >
      <button
        type="button"
        onClick={closeSpread}
        title={full ? "All spreads" : "All spreads (Esc)"}
        aria-label="All spreads"
        className={`flex shrink-0 items-center gap-2 rounded-lg border border-line bg-panel px-3 ${full ? "py-1" : "py-1.5"} text-mist text-sm hover:text-ink`}
      >
        <LayoutGrid className="size-4" aria-hidden="true" />
        <span className="hidden min-[1120px]:inline">All spreads</span>
      </button>
      <div className="ml-2 flex min-w-0 items-center gap-1">
        <h1 id="page-title" className="truncate font-semibold text-ink">
          {album.name}
        </h1>
        <button
          type="button"
          disabled={at <= 0}
          onClick={() => stepSpread(-1)}
          title="Previous spread (PageUp)"
          aria-label="Previous spread"
          className={`ml-2 ${ICON_BUTTON}`}
        >
          <ChevronLeft className="size-4" aria-hidden="true" />
        </button>
        <span className="whitespace-nowrap text-mist text-sm tabular-nums">
          {cover ? "Cover" : `Spread ${index + 1} of ${count}`}
        </span>
        <button
          type="button"
          disabled={at < 0 || at >= ids.length - 1}
          onClick={() => stepSpread(1)}
          title="Next spread (PageDown)"
          aria-label="Next spread"
          className={ICON_BUTTON}
        >
          <ChevronRight className="size-4" aria-hidden="true" />
        </button>
        <span className="ml-3 whitespace-nowrap text-dim text-sm">
          <SaveState />
        </span>
      </div>
      <div className="flex-1" />
      <ZoomControls />
      <button
        type="button"
        aria-pressed={guides}
        onClick={toggleGuides}
        title={`${guides ? "Hide" : "Show"} guides (${mod}+;)`}
        className={`${ICON_BUTTON} ${guides ? "text-ink" : ""}`}
      >
        <Ruler className="size-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        aria-pressed={proofing}
        onClick={toggleProof}
        title={`${proofing ? "Stop proofing" : "Proof colours for the export profile"} (${mod}+Shift+Y)`}
        className={`${ICON_BUTTON} ${proofing ? "text-gold" : ""}`}
      >
        <Printer className="size-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        aria-pressed={full}
        aria-label="Full screen"
        onClick={() => setFull(!full)}
        title={full ? "Leave full screen (F)" : "Full screen (F)"}
        className={`${ICON_BUTTON} ${full ? "text-gold" : ""}`}
      >
        {full ? (
          <Minimize className="size-4" aria-hidden="true" />
        ) : (
          <Maximize className="size-4" aria-hidden="true" />
        )}
      </button>
      <div className="ml-2 flex items-center gap-2">
        <UndoRedo undo={undo} redo={redo} />
      </div>
    </header>
  );
}

/** Zoom out, the zoom (click to fit), zoom in. */
function ZoomControls() {
  const view = useAlbum((s) => s.view);
  const spreadId = useEditor((s) => s.spreadId);
  const preset = useMemo(
    () => (view ? shownAlbum(view, spreadId).album.preset : undefined),
    [view, spreadId],
  );
  const fitted = useEditor((s) => s.view === null);
  const setView = useEditor((s) => s.setView);
  const mod = shortcutKeys("Mod")[0];
  if (!preset) return null;
  return (
    <div className="flex items-center">
      <button
        type="button"
        onClick={() => zoomStep(-1)}
        title={`Zoom out (${mod}+-)`}
        aria-label="Zoom out"
        className={ICON_BUTTON}
      >
        <Minus className="size-4" aria-hidden="true" />
      </button>
      <ZoomValue preset={preset} fitted={fitted} onFit={() => setView(null)} mod={mod} />
      <button
        type="button"
        onClick={() => zoomStep(1)}
        title={`Zoom in (${mod}+=)`}
        aria-label="Zoom in"
        className={ICON_BUTTON}
      >
        <Plus className="size-4" aria-hidden="true" />
      </button>
    </div>
  );
}

function ZoomValue({
  preset,
  fitted,
  onFit,
  mod,
}: {
  preset: AlbumView["album"]["preset"];
  fitted: boolean;
  onFit: () => void;
  mod: string | undefined;
}) {
  const { view } = useShownView(preset);
  return (
    <button
      type="button"
      onClick={onFit}
      title={`Fit the spread (${mod}+0)`}
      className={`w-16 rounded-lg py-1.5 text-center text-sm tabular-nums hover:bg-raised ${
        fitted ? "text-dim" : "text-ink"
      }`}
    >
      {zoomPercent(view.zoom)}%
    </button>
  );
}
