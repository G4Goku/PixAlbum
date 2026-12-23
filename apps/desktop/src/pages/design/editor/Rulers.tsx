import type { Unit } from "@pixalbum/bindings";
import { rulerTicks } from "../../../lib/editor/rulers";
import type { View } from "../../../lib/editor/viewport";

/** Ruler thickness in CSS pixels. */
export const RULER = 20;

/**
 * A ruler along the top (`x`) or left (`y`) of the canvas, in the preset's unit, measured from
 * the trim edge. `length` is the canvas side it runs along, in CSS pixels.
 */
export function Ruler({
  axis,
  unit,
  view,
  length,
}: {
  axis: "x" | "y";
  unit: Unit;
  view: View;
  length: number;
}) {
  const origin = axis === "x" ? view.x : view.y;
  const from = -origin / view.zoom;
  const to = (length - origin) / view.zoom;
  const ticks = length > 0 ? rulerTicks(unit, view.zoom, from, to) : [];
  const horizontal = axis === "x";

  return (
    <svg
      aria-hidden="true"
      width={horizontal ? length : RULER}
      height={horizontal ? RULER : length}
      className="block bg-canvas text-dim"
    >
      <g stroke="currentColor" strokeWidth={1} shapeRendering="crispEdges">
        {ticks.map((t) => {
          const at = Math.round(origin + t.mm * view.zoom) + 0.5;
          const reach = t.major ? RULER : 5;
          return horizontal ? (
            <line key={t.mm} x1={at} x2={at} y1={RULER - reach} y2={RULER} />
          ) : (
            <line key={t.mm} y1={at} y2={at} x1={RULER - reach} x2={RULER} />
          );
        })}
        {horizontal ? (
          <line x1={0} x2={length} y1={RULER - 0.5} y2={RULER - 0.5} className="text-line" />
        ) : (
          <line y1={0} y2={length} x1={RULER - 0.5} x2={RULER - 0.5} className="text-line" />
        )}
      </g>
      <g fill="currentColor" fontSize={10} className="tabular-nums">
        {ticks.map((t) => {
          if (!t.label) return null;
          const at = Math.round(origin + t.mm * view.zoom);
          return horizontal ? (
            <text key={t.mm} x={at + 3} y={10}>
              {t.label}
            </text>
          ) : (
            <text
              key={t.mm}
              x={10}
              y={at + 3}
              transform={`rotate(-90 10 ${at + 3})`}
              textAnchor="end"
            >
              {t.label}
            </text>
          );
        })}
      </g>
    </svg>
  );
}
