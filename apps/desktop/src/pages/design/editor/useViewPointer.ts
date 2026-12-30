import { type PointerEvent, type RefObject, useEffect, useRef, useState } from "react";
import { panBy, type View, zoomStop } from "../../../lib/editor/viewport";
import { type HeldKeys, type ViewTool, viewTool } from "../../../lib/editor/viewTool";
import { walking } from "../../../lib/focusWalk";
import { dialogOpen, typingOrDialog } from "../../../lib/keys";
import { currentView, useEditor, zoomTo } from "../../../store/editor";
import { useElements } from "../../../store/elements";

/** Pointer travel before a click with the zoom tool becomes a drag, in CSS pixels. */
const DRAG_PX = 3;
/** Zoom change per pixel dragged sideways with the zoom tool. */
const DRAG_ZOOM = 0.01;

type Gesture =
  | { kind: "pan"; x: number; y: number; from: View }
  | { kind: "zoom"; x: number; from: number; at: { x: number; y: number }; dragged: boolean };

/**
 * Moving around the spread, before crop and element work gets the mouse: the hand (H, Space or
 * the middle button) drags the view; the zoom tool (Z, or Ctrl+Space) zooms in with a click,
 * out with Alt+click, and smoothly with a drag to the right or left.
 */
export function useViewPointer(area: RefObject<HTMLDivElement | null>) {
  const held = useHeldKeys();
  const tool = useElements((s) => s.tool);
  const gesture = useRef<Gesture | null>(null);
  const [panning, setPanning] = useState(false);

  const stop = (): Gesture | null => {
    const g = gesture.current;
    gesture.current = null;
    setPanning(false);
    return g;
  };

  return {
    /** The view tool the mouse has now, or null. */
    active: viewTool(tool, held),
    panning,
    onPointerDown: (e: PointerEvent<HTMLDivElement>): boolean => {
      const keys = { space: held.space, ctrl: e.ctrlKey || e.metaKey, alt: e.altKey };
      const use: ViewTool | null =
        e.button === 1 ? "hand" : e.button === 0 ? viewTool(tool, keys) : null;
      const now = currentView()?.view;
      if (!use || !now) return false;
      e.preventDefault();
      e.currentTarget.setPointerCapture(e.pointerId);
      if (use === "hand") {
        gesture.current = { kind: "pan", x: e.clientX, y: e.clientY, from: now };
        setPanning(true);
        return true;
      }
      const r = area.current?.getBoundingClientRect();
      const at = { x: e.clientX - (r?.left ?? 0), y: e.clientY - (r?.top ?? 0) };
      gesture.current = { kind: "zoom", x: e.clientX, from: now.zoom, at, dragged: false };
      return true;
    },
    onPointerMove: (e: PointerEvent<HTMLDivElement>): boolean => {
      const g = gesture.current;
      if (!g) return false;
      const dx = e.clientX - g.x;
      if (g.kind === "pan") {
        useEditor.getState().setView(panBy(g.from, dx, e.clientY - g.y));
      } else if (g.dragged || Math.abs(dx) >= DRAG_PX) {
        g.dragged = true;
        zoomTo(g.from * Math.exp(dx * DRAG_ZOOM), g.at);
      }
      return true;
    },
    onPointerUp: (e: PointerEvent<HTMLDivElement>): boolean => {
      const g = stop();
      if (g?.kind === "zoom" && !g.dragged) zoomTo(zoomStop(g.from, e.altKey ? -1 : 1), g.at);
      return g !== null;
    },
    onPointerCancel: (): boolean => stop() !== null,
  };
}

const NONE: HeldKeys = { space: false, ctrl: false, alt: false };

/** Space, Ctrl and Alt while they are held (Space outside text fields only). */
function useHeldKeys(): HeldKeys {
  const [held, setHeld] = useState(NONE);
  useEffect(() => {
    const follow = (e: KeyboardEvent, space?: boolean) =>
      setHeld((h) => {
        const next = {
          space: space ?? h.space,
          ctrl: e.ctrlKey || e.metaKey,
          alt: e.altKey,
        };
        return next.space === h.space && next.ctrl === h.ctrl && next.alt === h.alt ? h : next;
      });
    const down = (e: KeyboardEvent) => {
      const typing = typingOrDialog(e) && !clickedButton(e);
      // Alt alone would send the keyboard to the window's menu.
      if (e.key === "Alt" && !typing) e.preventDefault();
      if (e.key !== " " || typing) return follow(e);
      e.preventDefault();
      follow(e, true);
    };
    const up = (e: KeyboardEvent) => follow(e, e.key === " " ? false : undefined);
    const reset = () => setHeld(NONE);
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

/** A button that has the keyboard only because it was clicked: Space is the hand's there. */
function clickedButton(e: KeyboardEvent): boolean {
  const t = e.target;
  return t instanceof HTMLButtonElement && !dialogOpen(e) && !walking();
}
