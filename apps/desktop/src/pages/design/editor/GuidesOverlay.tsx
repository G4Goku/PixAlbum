import type { Preset_Serialize as Preset } from "@pixalbum/bindings";
import { useMemo } from "react";
import { type Area, spreadGuides } from "../../../lib/editor/guides";
import type { View } from "../../../lib/editor/viewport";

/** Print guides in classic layout colours, readable over photos. */
const BLEED = "#E5484D";
const SAFE = "#5AC8FA";
const FOLD = "#FF5CA8";

/**
 * Over the canvas: the bleed (printed, then trimmed off) dimmed, and with guides on, the bleed
 * edge, each page's safe area, the fold and the gutter band. Never part of the print.
 */
export function GuidesOverlay({
  preset,
  view,
  size,
  guides,
}: {
  preset: Preset;
  view: View;
  size: { w: number; h: number };
  guides: boolean;
}) {
  const g = useMemo(() => spreadGuides(preset), [preset]);
  // Screen rectangles, snapped to half pixels so 1 px lines stay crisp.
  const rect = (a: Area) => {
    const x = Math.round(view.x + a.x * view.zoom) + 0.5;
    const y = Math.round(view.y + a.y * view.zoom) + 0.5;
    const r = Math.round(view.x + (a.x + a.w) * view.zoom) - 0.5;
    const b = Math.round(view.y + (a.y + a.h) * view.zoom) - 0.5;
    return { x, y, w: Math.max(0, r - x), h: Math.max(0, b - y) };
  };
  const bleed = rect(g.bleed);
  const trim = rect(g.trim);
  const path = (r: { x: number; y: number; w: number; h: number }) =>
    `M${r.x - 0.5} ${r.y - 0.5}h${r.w + 1}v${r.h + 1}h${-(r.w + 1)}z`;

  return (
    <svg
      aria-hidden="true"
      width={size.w}
      height={size.h}
      className="pointer-events-none absolute inset-0"
    >
      <path d={`${path(bleed)}${path(trim)}`} fillRule="evenodd" fill="#1E1E1E" opacity={0.55} />
      {guides && (
        <g fill="none" strokeWidth={1} shapeRendering="crispEdges">
          {g.gutter && <rect {...xywh(rect(g.gutter))} fill={FOLD} opacity={0.08} stroke="none" />}
          <rect {...xywh(bleed)} stroke={BLEED} opacity={0.8} />
          {g.safe.map((a) => (
            <rect
              key={`${a.x}:${a.y}`}
              {...xywh(rect(a))}
              stroke={SAFE}
              strokeDasharray="4 3"
              opacity={0.85}
            />
          ))}
          {g.fold !== null && (
            <line
              x1={Math.round(view.x + g.fold * view.zoom) + 0.5}
              x2={Math.round(view.x + g.fold * view.zoom) + 0.5}
              y1={bleed.y}
              y2={bleed.y + bleed.h}
              stroke={FOLD}
              opacity={0.85}
            />
          )}
        </g>
      )}
    </svg>
  );
}

function xywh(r: { x: number; y: number; w: number; h: number }) {
  return { x: r.x, y: r.y, width: r.w, height: r.h };
}
