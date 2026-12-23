import type { Element_Serialize as Element, Preset } from "@pixalbum/bindings";
import { type PointerEvent, type RefObject, useEffect, useRef } from "react";
import { subject } from "../../../lib/editor/align";
import { CLICK_SIZE, type DrawTool, newElement } from "../../../lib/editor/create";
import {
  type Box,
  boxCenter,
  boxFrom,
  elementBox,
  lineEnds,
  normDeg,
  type Pt,
  rectOf,
  rotationOf,
  union,
} from "../../../lib/editor/geometry";
import { spreadGuides } from "../../../lib/editor/guides";
import { hitElement, marqueeIds, withGroups } from "../../../lib/editor/hit";
import {
  elementTargets,
  joinTargets,
  pageTargets,
  SNAP_PX,
  snapBox,
  snapPoint,
  type Targets,
} from "../../../lib/editor/snap";
import {
  angleAt,
  HANDLE_SIGN,
  type Handle,
  lineBetween,
  moveBy,
  moveLineEnd,
  ROTATE_STEP,
  resizeBox,
  resizeRect,
  rotateGroup,
  scaleGroup,
} from "../../../lib/editor/transform";
import { toMm, type View } from "../../../lib/editor/viewport";
import { addElements, commitElements, shownElements, useElements } from "../../../store/elements";
import { startPhotoDrag } from "../../../store/photoDrag";
import { startTextEdit } from "../../../store/textEdit";

/** Pointer travel before a press becomes a drag, in CSS pixels. */
const DRAG_PX = 3;
/** How close the pointer must be to pick an element, in CSS pixels. */
const HIT_PX = 4;

type Gesture =
  | { kind: "press"; start: Pt; px: Pt; ids: number[]; reduce: boolean }
  | { kind: "move"; start: Pt; base: Element[]; ids: Set<number>; box: Box; targets: Targets }
  | {
      kind: "resize";
      handle: Handle;
      base: Element[];
      ids: Set<number>;
      box: Box;
      single: Element | null;
      targets: Targets;
    }
  | { kind: "rotate"; base: Element[]; ids: Set<number>; pivot: Pt; from: number; start: number }
  | { kind: "end"; end: 0 | 1; base: Element[]; id: number; targets: Targets }
  | { kind: "marquee"; start: Pt; before: number[] }
  | { kind: "draw"; tool: DrawTool; start: Pt; px: Pt; targets: Targets };

/**
 * Pointer work on the canvas: click to select (Shift or Ctrl adds), drag to move, handles to
 * resize (Shift keeps the ratio, Alt from the centre) or rotate (Shift in 15° steps), drag on
 * empty space for a marquee, and the drawing tools. Snaps to guides and other elements unless
 * Alt is held; a change saves as one undo step when the pointer is let go.
 */
export function useCanvasPointer(
  area: RefObject<HTMLDivElement | null>,
  preset: Preset,
  view: View,
) {
  const gesture = useRef<Gesture | null>(null);
  const latest = useRef({ preset, view });
  latest.current = { preset, view };

  const cancel = () => {
    if (!gesture.current) return false;
    gesture.current = null;
    useElements.getState().setPreview(null);
    useElements.getState().show({ lines: [], marquee: null, draft: null });
    return true;
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape" && cancel()) e.preventDefault();
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  });

  const at = (e: PointerEvent): { mm: Pt; px: Pt } => {
    const r = area.current?.getBoundingClientRect();
    const px = { x: e.clientX - (r?.left ?? 0), y: e.clientY - (r?.top ?? 0) };
    const [x, y] = toMm(latest.current.view, px.x, px.y);
    return { mm: { x, y }, px };
  };
  const tol = (n: number) => n / latest.current.view.zoom;
  const targetsWithout = (ids: ReadonlySet<number>): Targets =>
    joinTargets(
      pageTargets(spreadGuides(latest.current.preset)),
      elementTargets(shownElements(), ids),
    );

  const onPointerDown = (e: PointerEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    const { mm, px } = at(e);
    const els = useElements.getState();
    const shown = shownElements();
    const handle = (e.target as HTMLElement | SVGElement | null)?.closest("[data-handle]");
    const name = handle?.getAttribute("data-handle") ?? null;
    e.currentTarget.setPointerCapture(e.pointerId);
    if (els.hover !== null) els.show({ hover: null });
    if (name === "photo") {
      const frame = Number(handle?.getAttribute("data-frame"));
      const photo = Number(handle?.getAttribute("data-photo"));
      return startPhotoDrag(photo, frame, e.clientX, e.clientY);
    }

    if (els.tool !== "select") {
      const targets = targetsWithout(new Set());
      const start = e.altKey ? mm : snapPoint(mm, targets, tol(SNAP_PX)).p;
      gesture.current = { kind: "draw", tool: els.tool, start, px, targets };
      return;
    }
    const ids = new Set(els.selection);
    const chosen = shown.filter((el) => ids.has(el.id) && !el.locked);
    if (name && chosen.length > 0) {
      const box = union(chosen.map(elementBox)) as Box;
      const single = chosen.length === 1 ? (chosen[0] as Element) : null;
      if (name === "rotate") {
        const pivot = single ? boxCenter(elementBox(single)) : boxCenter(box);
        const start = single ? rotationOf(single) : 0;
        gesture.current = {
          kind: "rotate",
          base: shown,
          ids,
          pivot,
          from: angleAt(pivot, mm),
          start,
        };
      } else if (name === "end0" || name === "end1") {
        const id = (single as Element).id;
        const targets = targetsWithout(new Set([id]));
        gesture.current = { kind: "end", end: name === "end0" ? 0 : 1, base: shown, id, targets };
      } else {
        const targets = targetsWithout(ids);
        gesture.current = {
          kind: "resize",
          handle: name as Handle,
          base: shown,
          ids,
          box,
          single,
          targets,
        };
      }
      return;
    }

    const hit = hitElement(shown, mm, tol(HIT_PX));
    if (!hit) {
      const before = e.shiftKey || e.ctrlKey || e.metaKey ? els.selection : [];
      els.select(before);
      gesture.current = { kind: "marquee", start: mm, before };
      return;
    }
    const group = withGroups(shown, [hit.id]);
    if (e.shiftKey || e.ctrlKey || e.metaKey) {
      const all = group.every((id) => ids.has(id));
      const next = all
        ? els.selection.filter((id) => !group.includes(id))
        : [...els.selection, ...group.filter((id) => !ids.has(id))];
      els.select(next);
      if (all) return;
      gesture.current = { kind: "press", start: mm, px, ids: group, reduce: false };
      return;
    }
    const already = group.every((id) => ids.has(id));
    if (!already) els.select(group);
    gesture.current = { kind: "press", start: mm, px, ids: group, reduce: already };
  };

  const onPointerMove = (e: PointerEvent<HTMLDivElement>) => {
    const { mm, px } = at(e);
    const els = useElements.getState();
    const g = gesture.current;
    const snapOn = !e.altKey;
    if (!g) {
      if (els.tool === "select") {
        const hit = hitElement(shownElements(), mm, tol(HIT_PX));
        if ((hit?.id ?? null) !== els.hover) els.show({ hover: hit?.id ?? null });
      }
      return;
    }
    switch (g.kind) {
      case "press": {
        if (Math.hypot(px.x - g.px.x, px.y - g.px.y) < DRAG_PX) return;
        const base = shownElements();
        const ids = new Set(els.selection);
        const moving = base.filter((el) => ids.has(el.id) && !el.locked);
        if (moving.length === 0) {
          gesture.current = null;
          return;
        }
        const box = union(moving.map(elementBox)) as Box;
        gesture.current = {
          kind: "move",
          start: g.start,
          base,
          ids,
          box,
          targets: targetsWithout(ids),
        };
        els.show({ hover: null });
        onPointerMove(e);
        return;
      }
      case "move": {
        let dx = mm.x - g.start.x;
        let dy = mm.y - g.start.y;
        if (e.shiftKey) {
          if (Math.abs(dx) > Math.abs(dy)) dy = 0;
          else dx = 0;
        }
        const moved = { l: g.box.l + dx, t: g.box.t + dy, r: g.box.r + dx, b: g.box.b + dy };
        const s = snapOn ? snapBox(moved, g.targets, tol(SNAP_PX)) : { dx: 0, dy: 0, lines: [] };
        const fx = e.shiftKey && dx === 0 ? 0 : dx + s.dx;
        const fy = e.shiftKey && dy === 0 ? 0 : dy + s.dy;
        els.setPreview(
          g.base.map((el) => (g.ids.has(el.id) && !el.locked ? moveBy(el, fx, fy) : el)),
        );
        els.show({ lines: s.lines });
        return;
      }
      case "resize": {
        const [hx, hy] = HANDLE_SIGN[g.handle];
        const upright = !g.single || Math.abs(rotationOf(g.single)) % 360 < 1e-6;
        let p = mm;
        let lines = els.lines;
        if (snapOn && upright) {
          const s = snapBox({ l: mm.x, t: mm.y, r: mm.x, b: mm.y }, g.targets, tol(SNAP_PX), {
            x: hx !== 0 ? ["start"] : [],
            y: hy !== 0 ? ["start"] : [],
          });
          p = { x: mm.x + s.dx, y: mm.y + s.dy };
          lines = s.lines;
        } else lines = [];
        const opts = { ratio: e.shiftKey, centred: e.altKey };
        if (g.single) {
          const one = g.single;
          const rect = resizeRect(rectOf(one), rotationOf(one), g.handle, p, opts);
          els.setPreview(
            g.base.map((el) => (el.id === one.id ? ({ ...el, rect } as Element) : el)),
          );
        } else {
          const to = resizeBox(g.box, g.handle, p, opts);
          const scaled = new Map(
            scaleGroup(
              g.base.filter((el) => g.ids.has(el.id) && !el.locked),
              g.box,
              to,
            ).map((el) => [el.id, el]),
          );
          els.setPreview(g.base.map((el) => scaled.get(el.id) ?? el));
        }
        els.show({ lines });
        return;
      }
      case "rotate": {
        let delta = angleAt(g.pivot, mm) - g.from;
        if (e.shiftKey) delta = Math.round((g.start + delta) / ROTATE_STEP) * ROTATE_STEP - g.start;
        delta = normDeg(delta);
        const turned = new Map(
          rotateGroup(
            g.base.filter((el) => g.ids.has(el.id) && !el.locked),
            g.pivot,
            delta,
          ).map((el) => [el.id, el]),
        );
        els.setPreview(g.base.map((el) => turned.get(el.id) ?? el));
        return;
      }
      case "end": {
        const line = g.base.find((el) => el.id === g.id) as Element;
        let p = mm;
        let lines: typeof els.lines = [];
        if (e.shiftKey) {
          const ends = lineEnds(rectOf(line), rotationOf(line));
          p = snapAngle(ends[g.end === 0 ? 1 : 0], mm);
        } else if (snapOn) ({ p, lines } = snapPoint(mm, g.targets, tol(SNAP_PX)));
        const next = moveLineEnd(line, g.end, p);
        els.setPreview(g.base.map((el) => (el.id === g.id ? next : el)));
        els.show({ lines });
        return;
      }
      case "marquee": {
        const box = boxFrom(g.start, mm);
        const caught = withGroups(shownElements(), marqueeIds(shownElements(), box));
        els.select([...new Set([...g.before, ...caught])]);
        els.show({ marquee: box });
        return;
      }
      case "draw": {
        let p = mm;
        let lines: typeof els.lines = [];
        if (snapOn) ({ p, lines } = snapPoint(mm, g.targets, tol(SNAP_PX)));
        if (g.tool === "line") {
          if (e.shiftKey) p = snapAngle(g.start, p);
          const { rect, rotation } = lineBetween(g.start, p, 0);
          els.show({ draft: { tool: g.tool, rect, rotation }, lines });
        } else {
          if (e.shiftKey) {
            const side = Math.max(Math.abs(p.x - g.start.x), Math.abs(p.y - g.start.y));
            p = {
              x: g.start.x + Math.sign(p.x - g.start.x || 1) * side,
              y: g.start.y + Math.sign(p.y - g.start.y || 1) * side,
            };
          }
          const b = boxFrom(g.start, p);
          const rect = { x: b.l, y: b.t, w: b.r - b.l, h: b.b - b.t };
          els.show({ draft: { tool: g.tool, rect, rotation: 0 }, lines });
        }
        return;
      }
    }
  };

  const onPointerUp = (e: PointerEvent<HTMLDivElement>) => {
    const g = gesture.current;
    gesture.current = null;
    const els = useElements.getState();
    els.show({ lines: [], marquee: null });
    if (!g) return;
    const preview = els.preview;
    const moved = () => {
      const ids = new Set(els.selection);
      return (preview ?? []).filter((el) => ids.has(el.id));
    };
    switch (g.kind) {
      case "press":
        if (g.reduce && !e.shiftKey) els.select(g.ids);
        return;
      case "move":
        if (preview) void commitElements(preview, `Moved ${subject(moved())}`);
        return;
      case "resize":
        if (preview) void commitElements(preview, `Resized ${subject(moved())}`);
        return;
      case "rotate":
        if (preview) void commitElements(preview, `Rotated ${subject(moved())}`);
        return;
      case "end":
        if (preview) void commitElements(preview, "Changed the line");
        return;
      case "marquee":
        return;
      case "draw": {
        const draft = els.draft;
        els.show({ draft: null });
        els.setTool("select");
        const { px } = at(e);
        const clicked = !draft || Math.hypot(px.x - g.px.x, px.y - g.px.y) < DRAG_PX * 2;
        const [w, h] = CLICK_SIZE[g.tool];
        const rect = clicked
          ? { x: g.start.x - w / 2, y: g.start.y - h / 2, w, h }
          : (draft as NonNullable<typeof draft>).rect;
        const rotation = clicked ? 0 : (draft?.rotation ?? 0);
        const element = newElement(g.tool, rect, rotation);
        if (element.kind === "text") return startTextEdit(element);
        const name = subject([element]).replace(/^the /, "");
        void addElements([element], `Added ${/^[aeiou]/.test(name) ? "an" : "a"} ${name}`);
        return;
      }
    }
  };

  return {
    onPointerDown,
    onPointerMove,
    onPointerUp,
    onPointerCancel: () => cancel(),
    onPointerLeave: () => {
      if (!gesture.current) useElements.getState().show({ hover: null });
    },
  };
}

/** `p` moved onto the nearest 15° direction from `from`, keeping its distance. */
function snapAngle(from: Pt, p: Pt): Pt {
  const len = Math.hypot(p.x - from.x, p.y - from.y);
  const step = (ROTATE_STEP * Math.PI) / 180;
  const a = Math.round(Math.atan2(p.y - from.y, p.x - from.x) / step) * step;
  return { x: from.x + len * Math.cos(a), y: from.y + len * Math.sin(a) };
}
