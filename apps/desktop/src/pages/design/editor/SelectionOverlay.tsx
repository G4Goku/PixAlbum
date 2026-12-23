import type { Element_Serialize as Element } from "@pixalbum/bindings";
import {
  type Box,
  corners,
  elementBox,
  isLine,
  lineEnds,
  type Pt,
  rectOf,
  rotateAbout,
  rotationOf,
  union,
} from "../../../lib/editor/geometry";
import { HANDLES, type Handle } from "../../../lib/editor/transform";
import { toScreen, type View } from "../../../lib/editor/viewport";
import { useElements } from "../../../store/elements";

const SELECT = "#F8B929";
const SMART = "#E040FB";
/** Handle size and the rotate handle's distance above the top edge, in CSS pixels. */
const HANDLE = 8;
const ROTATE_GAP = 22;

/** Where each handle sits on a box (0 to 1 across, 0 to 1 down) and its direction. */
const SPOT: Record<Handle, [number, number, number]> = {
  nw: [0, 0, 225],
  n: [0.5, 0, 270],
  ne: [1, 0, 315],
  e: [1, 0.5, 0],
  se: [1, 1, 45],
  s: [0.5, 1, 90],
  sw: [0, 1, 135],
  w: [0, 0.5, 180],
};
const CURSORS = ["ew-resize", "nwse-resize", "ns-resize", "nesw-resize"];

function cursorFor(deg: number): string {
  const i = Math.round((((deg % 180) + 180) % 180) / 45) % 4;
  return CURSORS[i] as string;
}

/**
 * Over the canvas: the element under the pointer, the selection with its handles (8 to resize,
 * one to rotate; a line has one at each end), the marquee, the element being drawn and smart
 * guides. Only the handles take the pointer.
 */
export function SelectionOverlay({
  elements,
  view,
  size,
}: {
  elements: readonly Element[];
  view: View;
  size: { w: number; h: number };
}) {
  const selection = useElements((s) => s.selection);
  const hover = useElements((s) => s.hover);
  const lines = useElements((s) => s.lines);
  const marquee = useElements((s) => s.marquee);
  const draft = useElements((s) => s.draft);
  const screen = (p: Pt): Pt => {
    const [x, y] = toScreen(view, p.x, p.y);
    return { x, y };
  };
  const points = (ps: readonly Pt[]) =>
    ps
      .map(screen)
      .map((p) => `${p.x},${p.y}`)
      .join(" ");
  const outline = (e: Element) =>
    isLine(e) ? lineEnds(rectOf(e), rotationOf(e)) : corners(rectOf(e), rotationOf(e));

  const ids = new Set(selection);
  const chosen = elements.filter((e) => ids.has(e.id));
  const hovered = hover !== null && !ids.has(hover) ? elements.find((e) => e.id === hover) : null;
  const movable = chosen.filter((e) => !e.locked);
  const single = movable.length === 1 && chosen.length === 1 ? (movable[0] as Element) : null;
  const group = movable.length > 1 ? union(movable.map(elementBox)) : null;

  return (
    <svg
      aria-hidden="true"
      width={size.w}
      height={size.h}
      className="pointer-events-none absolute inset-0"
    >
      {hovered && (
        <polygon points={points(outline(hovered))} fill="none" stroke={SELECT} opacity={0.6} />
      )}
      {chosen.map((e) => (
        <polygon
          key={e.id}
          points={points(outline(e))}
          fill="none"
          stroke={SELECT}
          strokeWidth={e.locked ? 1 : 1.5}
          strokeDasharray={e.locked ? "3 3" : undefined}
        />
      ))}
      {group && <GroupHandles box={group} screen={screen} />}
      {single && !isLine(single) && <ElementHandles element={single} screen={screen} />}
      {single && isLine(single) && <LineHandles element={single} screen={screen} />}
      {marquee && (
        <rect
          {...boxRect(marquee, screen)}
          fill={SELECT}
          fillOpacity={0.08}
          stroke={SELECT}
          strokeWidth={1}
        />
      )}
      {draft &&
        (draft.tool === "line" ? (
          <polyline
            points={points(lineEnds(draft.rect, draft.rotation))}
            stroke={SELECT}
            strokeDasharray="4 3"
          />
        ) : (
          <polygon
            points={points(corners(draft.rect, draft.rotation))}
            fill="none"
            stroke={SELECT}
            strokeDasharray="4 3"
          />
        ))}
      {lines.map((l) => {
        const [a, b] =
          l.axis === "x"
            ? [screen({ x: l.at, y: l.from }), screen({ x: l.at, y: l.to })]
            : [screen({ x: l.from, y: l.at }), screen({ x: l.to, y: l.at })];
        return (
          <line
            key={`${l.axis}${l.at}`}
            x1={a.x}
            y1={a.y}
            x2={b.x}
            y2={b.y}
            stroke={SMART}
            strokeWidth={1}
          />
        );
      })}
    </svg>
  );
}

function boxRect(b: Box, screen: (p: Pt) => Pt) {
  const a = screen({ x: b.l, y: b.t });
  const c = screen({ x: b.r, y: b.b });
  return { x: a.x, y: a.y, width: c.x - a.x, height: c.y - a.y };
}

/** A resize handle centred on `at`, turned `deg`. */
function Square({ name, at, deg }: { name: Handle; at: Pt; deg: number }) {
  return (
    <rect
      data-handle={name}
      x={at.x - HANDLE / 2}
      y={at.y - HANDLE / 2}
      width={HANDLE}
      height={HANDLE}
      rx={1.5}
      transform={deg ? `rotate(${deg} ${at.x} ${at.y})` : undefined}
      fill="#FFFFFF"
      stroke={SELECT}
      strokeWidth={1.5}
      pointerEvents="all"
      style={{ cursor: cursorFor(SPOT[name][2] + deg) }}
    />
  );
}

function RotateHandle({ from, at }: { from: Pt; at: Pt }) {
  return (
    <>
      <line x1={from.x} y1={from.y} x2={at.x} y2={at.y} stroke={SELECT} strokeWidth={1} />
      <circle
        data-handle="rotate"
        cx={at.x}
        cy={at.y}
        r={5}
        fill="#FFFFFF"
        stroke={SELECT}
        strokeWidth={1.5}
        pointerEvents="all"
        style={{ cursor: "grab" }}
      >
        <title>Rotate (Shift: 15° steps)</title>
      </circle>
    </>
  );
}

function ElementHandles({ element, screen }: { element: Element; screen: (p: Pt) => Pt }) {
  const r = rectOf(element);
  const deg = rotationOf(element);
  const c = { x: r.x + r.w / 2, y: r.y + r.h / 2 };
  const spot = (name: Handle) => {
    const [fx, fy] = SPOT[name];
    return screen(rotateAbout({ x: r.x + fx * r.w, y: r.y + fy * r.h }, c, deg));
  };
  const top = spot("n");
  const up = rotateAbout({ x: 0, y: -ROTATE_GAP }, { x: 0, y: 0 }, deg);
  return (
    <>
      <RotateHandle from={top} at={{ x: top.x + up.x, y: top.y + up.y }} />
      {HANDLES.map((name) => (
        <Square key={name} name={name} at={spot(name)} deg={deg} />
      ))}
    </>
  );
}

function GroupHandles({ box, screen }: { box: Box; screen: (p: Pt) => Pt }) {
  const spot = (name: Handle) => {
    const [fx, fy] = SPOT[name];
    return screen({ x: box.l + fx * (box.r - box.l), y: box.t + fy * (box.b - box.t) });
  };
  const top = spot("n");
  return (
    <>
      <rect
        {...boxRect(box, screen)}
        fill="none"
        stroke={SELECT}
        strokeDasharray="4 3"
        strokeWidth={1}
      />
      <RotateHandle from={top} at={{ x: top.x, y: top.y - ROTATE_GAP }} />
      {HANDLES.map((name) => (
        <Square key={name} name={name} at={spot(name)} deg={0} />
      ))}
    </>
  );
}

function LineHandles({ element, screen }: { element: Element; screen: (p: Pt) => Pt }) {
  const ends = lineEnds(rectOf(element), rotationOf(element)).map(screen);
  return (
    <>
      {ends.map((p, i) => (
        <circle
          key={i === 0 ? "end0" : "end1"}
          data-handle={i === 0 ? "end0" : "end1"}
          cx={p.x}
          cy={p.y}
          r={5}
          fill="#FFFFFF"
          stroke={SELECT}
          strokeWidth={1.5}
          pointerEvents="all"
          style={{ cursor: "crosshair" }}
        />
      ))}
    </>
  );
}
