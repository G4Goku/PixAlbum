import type { Album_Serialize as Album } from "@pixalbum/bindings";
import type { CanvasKit } from "canvaskit-wasm";
import { type MouseEvent, type PointerEvent, useEffect, useMemo, useRef, useState } from "react";
import { hitElement } from "../../../lib/editor/hit";
import { panBy, toMm, type View } from "../../../lib/editor/viewport";
import { typingOrDialog } from "../../../lib/keys";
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

/** A context lost more often than this is given up on. */
const MAX_RESTARTS = 3;
/** Zoom change per wheel pixel with Ctrl held. */
const WHEEL_ZOOM = 0.002;
/** How close a dropped photo must be to a frame, in CSS pixels. */
const DROP_PX = 4;
/** How close a double-click must be to a text box, in CSS pixels. */
const TEXT_HIT_PX = 4;

/**
 * The canvas area: rulers, the spread on its WebGL canvas and the guides over it. Ctrl+wheel
 * zooms at the pointer; the wheel scrolls (Shift for sideways), or zooms the photo in crop mode;
 * Space-drag or the middle button pans. Photos dragged from the Photos panel land here.
 */
export function EditorStage({ ck, album, index }: { ck: CanvasKit; album: Album; index: number }) {
  const area = useRef<HTMLDivElement>(null);
  const size = useEditor((s) => s.size);
  const guides = useEditor((s) => s.guides);
  const { view } = useShownView(album.preset);
  const dpr = useDevicePixelRatio();
  const space = useSpaceHeld();
  const [restarts, setRestarts] = useState(0);
  const [failure, setFailure] = useState<string | null>(null);
  const pan = useRef<{ x: number; y: number; from: View } | null>(null);
  const [panning, setPanning] = useState(false);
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
      if (useCrop.getState().frame !== null && !(e.ctrlKey || e.metaKey)) {
        wheelCrop(dy || dx);
      } else if (e.ctrlKey || e.metaKey) {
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

  // Space-drag and the middle button pan; crop mode takes what it needs; the rest is element
  // work on the canvas.
  const stopPan = () => {
    if (!pan.current) return false;
    pan.current = null;
    setPanning(false);
    return true;
  };
  const pointer = {
    onPointerDown: (e: PointerEvent<HTMLDivElement>) => {
      if (!(e.button === 1 || (e.button === 0 && space))) {
        if (!crop.onPointerDown(e)) canvas.onPointerDown(e);
        return;
      }
      e.preventDefault();
      e.currentTarget.setPointerCapture(e.pointerId);
      pan.current = { x: e.clientX, y: e.clientY, from: view };
      setPanning(true);
    },
    onPointerMove: (e: PointerEvent<HTMLDivElement>) => {
      const p = pan.current;
      if (p) useEditor.getState().setView(panBy(p.from, e.clientX - p.x, e.clientY - p.y));
      else if (!crop.onPointerMove(e)) canvas.onPointerMove(e);
    },
    onPointerUp: (e: PointerEvent<HTMLDivElement>) => {
      if (!stopPan() && !crop.onPointerUp()) canvas.onPointerUp(e);
    },
    onPointerCancel: () => {
      if (!stopPan() && !crop.onPointerCancel()) canvas.onPointerCancel();
    },
    onPointerLeave: canvas.onPointerLeave,
    onDoubleClick: (e: MouseEvent<HTMLDivElement>) => {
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
  const cursor = panning
    ? "cursor-grabbing"
    : space
      ? "cursor-grab"
      : cropping
        ? "cursor-move"
        : tool !== "select"
          ? "cursor-crosshair"
          : "";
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

/** True while Space is held (outside text fields), for panning. */
function useSpaceHeld(): boolean {
  const [held, setHeld] = useState(false);
  useEffect(() => {
    const down = (e: KeyboardEvent) => {
      if (e.key !== " " || typingOrDialog(e)) return;
      e.preventDefault();
      setHeld(true);
    };
    const up = (e: KeyboardEvent) => {
      if (e.key === " ") setHeld(false);
    };
    const reset = () => setHeld(false);
    window.addEventListener("keydown", down);
    window.addEventListener("keyup", up);
    window.addEventListener("blur", reset);
    return () => {
      window.removeEventListener("keydown", down);
      window.removeEventListener("keyup", up);
      window.removeEventListener("blur", reset);
    };
  }, []);
  return held;
}
