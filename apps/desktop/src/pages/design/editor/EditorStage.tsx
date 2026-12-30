import type { Album_Serialize as Album } from "@pixalbum/bindings";
import type { CanvasKit } from "canvaskit-wasm";
import { type MouseEvent, type PointerEvent, useEffect, useMemo, useRef, useState } from "react";
import { isDrawTool } from "../../../lib/editor/create";
import { hitElement } from "../../../lib/editor/hit";
import { panBy, toMm } from "../../../lib/editor/viewport";
import type { ViewTool } from "../../../lib/editor/viewTool";
import { useBackgroundPreview } from "../../../store/background";
import { useCrop, wheelCrop } from "../../../store/crop";
import { currentView, useEditor, useShownView, zoomTo } from "../../../store/editor";
import { shownElements, useElements } from "../../../store/elements";
import { setDropTarget } from "../../../store/photoDrag";
import { startTextEdit, useTextEdit } from "../../../store/textEdit";
import { CommentPins } from "./CommentPins";
import { CropOverlay } from "./CropOverlay";
import { EditorCanvas } from "./EditorCanvas";
import { GuidesOverlay } from "./GuidesOverlay";
import { ProofOverlay } from "./ProofOverlay";
import { RULER, Ruler } from "./Rulers";
import { SelectionOverlay } from "./SelectionOverlay";
import { TextEditor } from "./TextEditor";
import { ToolRail } from "./ToolRail";
import { useCanvasPointer } from "./useCanvasPointer";
import { useCropPointer } from "./useCropPointer";
import { useViewPointer } from "./useViewPointer";

/** A context lost more often than this is given up on. */
const MAX_RESTARTS = 3;
/** Zoom change per wheel pixel with Ctrl held. */
const WHEEL_ZOOM = 0.002;
/** How close a dropped photo must be to a frame, in CSS pixels. */
const DROP_PX = 4;
const VIEW_CURSORS: Record<ViewTool, string> = {
  hand: "cursor-grab",
  zoomIn: "cursor-zoom-in",
  zoomOut: "cursor-zoom-out",
};
/** How close a double-click must be to a text box, in CSS pixels. */
const TEXT_HIT_PX = 4;

/**
 * The canvas area: rulers, the spread on its WebGL canvas and the guides over it. Ctrl+wheel
 * (or Alt) zooms at the pointer; the wheel scrolls (Shift for sideways), or zooms the photo in
 * crop mode; the hand and zoom tools, or the keys that lend them, come before element work. Photos dragged from the Photos panel land here.
 */
export function EditorStage({ ck, album, index }: { ck: CanvasKit; album: Album; index: number }) {
  const area = useRef<HTMLDivElement>(null);
  const size = useEditor((s) => s.size);
  const guides = useEditor((s) => s.guides);
  const { view } = useShownView(album.preset);
  const dpr = useDevicePixelRatio();
  const moving = useViewPointer(area);
  const [restarts, setRestarts] = useState(0);
  const [failure, setFailure] = useState<string | null>(null);
  const canvas = useCanvasPointer(area, album.preset, view);
  const crop = useCropPointer(area, view);
  const cropping = useCrop((s) => s.frame !== null);
  const editing = useTextEdit((s) => s.element);
  const viewNow = useRef(view);
  viewNow.current = view;
  const tool = useElements((s) => s.tool);
  const preview = useElements((s) => s.preview);
  const background = useBackgroundPreview((s) => s.background);
  // A change under way is drawn in place of the saved elements or background.
  const shown = useMemo(
    () =>
      preview || background
        ? {
            ...album,
            spreads: album.spreads.map((s, i) =>
              i === index
                ? { ...s, elements: preview ?? s.elements, background: background ?? s.background }
                : s,
            ),
          }
        : album,
    [album, index, preview, background],
  );

  useEffect(() => {
    const el = area.current;
    if (!el) return;
    const observer = new ResizeObserver(([entry]) => {
      if (!entry) return;
      const { width, height } = entry.contentRect;
      useEditor.getState().setSize({ w: Math.round(width), h: Math.round(height) });
    });
    observer.observe(el);
    const onWheel = (e: WheelEvent) => {
      e.preventDefault();
      const current = currentView();
      if (!current) return;
      const unit = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? el.clientHeight : 1;
      const dx = e.deltaX * unit;
      const dy = e.deltaY * unit;
      const zooming = e.ctrlKey || e.metaKey || e.altKey;
      if (useCrop.getState().frame !== null && !zooming) {
        wheelCrop(dy || dx);
      } else if (zooming) {
        const r = el.getBoundingClientRect();
        const at = { x: e.clientX - r.left, y: e.clientY - r.top };
        zoomTo(current.view.zoom * Math.exp(-dy * WHEEL_ZOOM), at);
      } else if (e.shiftKey) {
        useEditor.getState().setView(panBy(current.view, -(dx || dy), 0));
      } else {
        useEditor.getState().setView(panBy(current.view, -dx, -dy));
      }
    };
    el.addEventListener("wheel", onWheel, { passive: false });
    return () => {
      observer.disconnect();
      el.removeEventListener("wheel", onWheel);
    };
  }, []);

  useEffect(
    () =>
      setDropTarget({
        locate: (cx, cy) => {
          const r = area.current?.getBoundingClientRect();
          if (!r || cx < r.left || cx > r.right || cy < r.top || cy > r.bottom) return null;
          const [x, y] = toMm(viewNow.current, cx - r.left, cy - r.top);
          return { at: { x, y }, tol: DROP_PX / viewNow.current.zoom };
        },
      }),
    [],
  );

  const onFailed = (lost: boolean) => {
    if (lost && restarts < MAX_RESTARTS) setRestarts((n) => n + 1);
    else setFailure("The editor needs WebGL graphics, and this computer did not provide them.");
  };

  // The view tools come first; crop mode takes what it needs; the rest is element work.
  const pointer = {
    onPointerDown: (e: PointerEvent<HTMLDivElement>) => {
      if (!moving.onPointerDown(e) && !crop.onPointerDown(e)) canvas.onPointerDown(e);
    },
    onPointerMove: (e: PointerEvent<HTMLDivElement>) => {
      if (!moving.onPointerMove(e) && !crop.onPointerMove(e)) canvas.onPointerMove(e);
    },
    onPointerUp: (e: PointerEvent<HTMLDivElement>) => {
      if (!moving.onPointerUp(e) && !crop.onPointerUp()) canvas.onPointerUp(e);
    },
    onPointerCancel: () => {
      if (!moving.onPointerCancel() && !crop.onPointerCancel()) canvas.onPointerCancel();
    },
    onPointerLeave: canvas.onPointerLeave,
    onDoubleClick: (e: MouseEvent<HTMLDivElement>) => {
      if (moving.active) return;
      // A text box opens for typing; a photo frame goes into crop mode.
      const r = area.current?.getBoundingClientRect();
      const [x, y] = toMm(view, e.clientX - (r?.left ?? 0), e.clientY - (r?.top ?? 0));
      const hit = hitElement(shownElements(), { x, y }, TEXT_HIT_PX / view.zoom);
      if (useElements.getState().tool === "select" && hit?.kind === "text" && !hit.locked) {
        startTextEdit(hit);
      } else crop.onDoubleClick(e);
    },
  };

  const spread = album.spreads[index];
  const elements = preview ?? spread?.elements ?? [];
  const cursor = cropping ? "cursor-move" : isDrawTool(tool) ? "cursor-crosshair" : "";
  const viewCursor = moving.panning
    ? "cursor-grabbing"
    : moving.active && VIEW_CURSORS[moving.active];
  return (
    <div
      className="grid min-h-0 min-w-0 flex-1"
      style={{ gridTemplateColumns: `${RULER}px 1fr`, gridTemplateRows: `${RULER}px 1fr` }}
    >
      <div
        title={`Rulers in ${album.preset.unit}, from the trim edge`}
        className="flex items-center justify-center border-line border-r border-b bg-canvas text-[9px] text-dim"
      >
        {album.preset.unit}
      </div>
      <div className="overflow-hidden">
        <Ruler axis="x" unit={album.preset.unit} view={view} length={size.w} />
      </div>
      <div className="overflow-hidden">
        <Ruler axis="y" unit={album.preset.unit} view={view} length={size.h} />
      </div>
      <div
        ref={area}
        className={`relative touch-none overflow-hidden bg-panel ${cursor}`}
        {...pointer}
      >
        {failure ? (
          <p className="absolute inset-0 flex items-center justify-center px-8 text-center text-dim text-sm">
            {failure}
          </p>
        ) : (
          spread && (
            <>
              <EditorCanvas
                key={restarts}
                ck={ck}
                album={shown}
                index={index}
                view={view}
                size={size}
                dpr={dpr}
                hide={editing?.id}
                onFailed={onFailed}
              />
              <ProofOverlay preset={album.preset} view={view} dpr={dpr} />
              <GuidesOverlay preset={album.preset} view={view} size={size} guides={guides} />
              {editing ? (
                <TextEditor view={view} />
              ) : cropping ? (
                <CropOverlay elements={elements} view={view} size={size} />
              ) : (
                <SelectionOverlay elements={elements} view={view} size={size} />
              )}
              <CommentPins preset={album.preset} view={view} elements={elements} />
              {viewCursor && <div className={`absolute inset-0 ${viewCursor}`} />}
              <ToolRail />
            </>
          )
        )}
      </div>
    </div>
  );
}

/** Device pixels per CSS pixel, updated when the window moves to another screen. */
function useDevicePixelRatio(): number {
  const [dpr, setDpr] = useState(() => window.devicePixelRatio || 1);
  useEffect(() => {
    const query = matchMedia(`(resolution: ${dpr}dppx)`);
    const changed = () => setDpr(window.devicePixelRatio || 1);
    query.addEventListener("change", changed);
    return () => query.removeEventListener("change", changed);
  }, [dpr]);
  return dpr;
}
