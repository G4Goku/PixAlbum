import type { Album_Serialize as Album } from "@pixalbum/bindings";
import type { CanvasKit } from "canvaskit-wasm";
import { type PointerEvent, useEffect, useRef, useState } from "react";
import { panBy, type View } from "../../../lib/editor/viewport";
import { typingOrDialog } from "../../../lib/keys";
import { currentView, useEditor, useShownView, zoomTo } from "../../../store/editor";
import { EditorCanvas } from "./EditorCanvas";
import { GuidesOverlay } from "./GuidesOverlay";
import { RULER, Ruler } from "./Rulers";

/** A context lost more often than this is given up on. */
const MAX_RESTARTS = 3;
/** Zoom change per wheel pixel with Ctrl held. */
const WHEEL_ZOOM = 0.002;

/**
 * The canvas area: rulers, the spread on its WebGL canvas and the guides over it. Ctrl+wheel
 * zooms at the pointer; the wheel scrolls (Shift for sideways); Space-drag or the middle button
 * pans.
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
      if (e.ctrlKey || e.metaKey) {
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

  const onFailed = (lost: boolean) => {
    if (lost && restarts < MAX_RESTARTS) setRestarts((n) => n + 1);
    else setFailure("The editor needs WebGL graphics, and this computer did not provide them.");
  };

  const pointer = {
    onPointerDown: (e: PointerEvent<HTMLDivElement>) => {
      if (!(e.button === 1 || (e.button === 0 && space))) return;
      e.preventDefault();
      e.currentTarget.setPointerCapture(e.pointerId);
      pan.current = { x: e.clientX, y: e.clientY, from: view };
      setPanning(true);
    },
    onPointerMove: (e: PointerEvent<HTMLDivElement>) => {
      const p = pan.current;
      if (p) useEditor.getState().setView(panBy(p.from, e.clientX - p.x, e.clientY - p.y));
    },
    onPointerUp: () => {
      pan.current = null;
      setPanning(false);
    },
    onPointerCancel: () => {
      pan.current = null;
      setPanning(false);
    },
  };

  const spread = album.spreads[index];
  return (
    <div
      className="grid min-h-0 flex-1"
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
        className={`relative overflow-hidden bg-panel ${
          panning ? "cursor-grabbing" : space ? "cursor-grab" : ""
        }`}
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
                album={album}
                index={index}
                view={view}
                size={size}
                dpr={dpr}
                onFailed={onFailed}
              />
              <GuidesOverlay preset={album.preset} view={view} size={size} guides={guides} />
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
