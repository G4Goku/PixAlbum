import type { AlbumView_Serialize as AlbumView } from "@pixalbum/bindings";
import type { CanvasKit } from "canvaskit-wasm";
import { ChevronLeft, ChevronRight, LayoutGrid, Minus, Plus, Ruler } from "lucide-react";
import { useEffect, useState } from "react";
import { errorMessage } from "../../../lib/app";
import { loadCanvasKit } from "../../../lib/canvaskit";
import { zoomPercent } from "../../../lib/editor/viewport";
import { shortcutKeys } from "../../../lib/shortcuts";
import { useAlbum } from "../../../store/album";
import { stepSpread, useEditor, useShownView, zoomStep } from "../../../store/editor";
import { followPhotoList, usePhotoList } from "../../../store/photoList";
import { useProject } from "../../../store/project";
import { SaveState, UndoRedo } from "../AlbumEditor";
import { ArrangePanel } from "./ArrangePanel";
import { EditorStage } from "./EditorStage";
import { LeftPanel } from "./LeftPanel";
import { PhotoDragGhost } from "./PhotoDragGhost";
import { SpreadStrip } from "./SpreadStrip";

const NO_ELEMENTS: never[] = [];

const ICON_BUTTON =
  "rounded-lg p-2 text-mist hover:bg-raised hover:text-ink disabled:cursor-not-allowed disabled:opacity-40";

/** One spread of the open album, on a canvas drawn the way it prints, with the strip below. */
export function SpreadEditor({ view, spreadId }: { view: AlbumView; spreadId: number }) {
  const engine = useCanvasKit();
  const index = view.album.spreads.findIndex((s) => s.id === spreadId);
  usePhotosFollowed();

  return (
    <section aria-labelledby="page-title" className="relative flex h-full flex-col">
      <EditorBar view={view} index={index} />
      {engine.ck && index >= 0 ? (
        <>
          <div className="flex min-h-0 flex-1">
            <LeftPanel
              album={view.album}
              elements={view.album.spreads[index]?.elements ?? NO_ELEMENTS}
            />
            <EditorStage ck={engine.ck} album={view.album} index={index} />
            <ArrangePanel
              preset={view.album.preset}
              spread={view.album.spreads[index]}
              elements={view.album.spreads[index]?.elements ?? NO_ELEMENTS}
            />
          </div>
          <SpreadStrip ck={engine.ck} view={view} spreadId={spreadId} />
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

function EditorBar({ view, index }: { view: AlbumView; index: number }) {
  const { album, undo, redo } = view;
  const closeSpread = useEditor((s) => s.closeSpread);
  const guides = useEditor((s) => s.guides);
  const toggleGuides = useEditor((s) => s.toggleGuides);
  const mod = shortcutKeys("Mod")[0];
  const count = album.spreads.length;

  return (
    <header className="flex h-14 shrink-0 items-center gap-2 border-line border-b px-4">
      <button
        type="button"
        onClick={closeSpread}
        title="All spreads (Esc)"
        className="flex items-center gap-2 rounded-lg border border-line bg-panel px-3 py-1.5 text-mist text-sm hover:text-ink"
      >
        <LayoutGrid className="size-4" aria-hidden="true" />
        All spreads
      </button>
      <div className="ml-2 flex min-w-0 items-center gap-1">
        <h1 id="page-title" className="truncate font-semibold text-ink">
          {album.name}
        </h1>
        <button
          type="button"
          disabled={index <= 0}
          onClick={() => stepSpread(-1)}
          title="Previous spread (PageUp)"
          aria-label="Previous spread"
          className={`ml-2 ${ICON_BUTTON}`}
        >
          <ChevronLeft className="size-4" aria-hidden="true" />
        </button>
        <span className="whitespace-nowrap text-mist text-sm tabular-nums">
          Spread {index + 1} of {count}
        </span>
        <button
          type="button"
          disabled={index < 0 || index >= count - 1}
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
      <div className="ml-2 flex items-center gap-2">
        <UndoRedo undo={undo} redo={redo} />
      </div>
    </header>
  );
}

/** Zoom out, the zoom (click to fit), zoom in. */
function ZoomControls() {
  const preset = useAlbum((s) => s.view?.album.preset);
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
