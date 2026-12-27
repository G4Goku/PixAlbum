import { type Ornament, ornament } from "@pixalbum/renderer";
import { type PointerEvent, useRef } from "react";
import { inPack, PACKS } from "../../../lib/editor/ornaments";
import { addOrnament, startOrnamentDrag, useOrnamentDrag } from "../../../store/ornaments";

/** Pointer travel before a press on a tile becomes a drag, in CSS pixels. */
const DRAG_PX = 4;
/** Art this many times wider than tall gets a full-width tile. */
const WIDE = 2.5;
/** Tiles a strip's preview shows. */
const STRIP_TILES = 4;

/** The ornament packs: click a tile to add it to the right page, or drag it onto the spread. */
export function OrnamentsPanel() {
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <FoilGradient />
      <p className="px-3 pt-2 text-dim text-xs">Click to add one, or drag it onto the spread.</p>
      <div className="min-h-0 flex-1 overflow-y-auto px-3 pb-3">
        {PACKS.map(({ pack, name }) => (
          <section key={pack} aria-label={name} className="mt-3">
            <h3 className="text-mist text-xs">{name}</h3>
            <ul className="mt-1.5 grid grid-cols-2 gap-1.5">
              {inPack(pack).map((o) => (
                <OrnamentTile key={o.id} o={o} />
              ))}
            </ul>
          </section>
        ))}
      </div>
      <OrnamentGhost />
    </div>
  );
}

function OrnamentTile({ o }: { o: Ornament }) {
  const press = useRef<{ x: number; y: number } | null>(null);
  const dragged = useRef(false);
  // Strips and dividers take a full-width tile.
  const wide = o.kind === "strip" || o.view[0] / o.view[1] >= WIDE;

  const onPointerDown = (e: PointerEvent<HTMLButtonElement>) => {
    if (e.button !== 0) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    press.current = { x: e.clientX, y: e.clientY };
    dragged.current = false;
  };
  const onPointerMove = (e: PointerEvent<HTMLButtonElement>) => {
    const p = press.current;
    if (!p || Math.hypot(e.clientX - p.x, e.clientY - p.y) < DRAG_PX) return;
    press.current = null;
    dragged.current = true;
    startOrnamentDrag(o.id, e.clientX, e.clientY);
  };

  return (
    <li className={wide ? "col-span-2" : undefined}>
      <button
        type="button"
        aria-label={o.name}
        title={`${o.name}: click to add, or drag onto the spread`}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={() => {
          press.current = null;
        }}
        onClick={() => {
          if (!dragged.current) void addOrnament(o.id);
        }}
        className={`flex w-full touch-none items-center justify-center rounded-md bg-panel p-2 hover:bg-raised ${
          wide ? "h-12" : "aspect-square"
        }`}
      >
        <OrnamentArt o={o} className="max-h-full max-w-full" />
      </button>
    </li>
  );
}

/** The ornament as SVG from the same path data the renderers draw; strips show a few tiles. */
export function OrnamentArt({ o, className }: { o: Ornament; className?: string }) {
  const [vw, vh] = o.view;
  const tiles = o.kind === "strip" ? STRIP_TILES : 1;
  const fill = o.pack === "film" ? "currentColor" : "url(#ornament-foil)";
  return (
    <svg
      viewBox={`0 0 ${vw * tiles} ${vh}`}
      aria-hidden="true"
      className={`${className ?? ""} ${o.pack === "film" ? "text-ink" : ""}`}
      style={{ aspectRatio: `${vw * tiles} / ${vh}` }}
    >
      {Array.from({ length: tiles }, (_, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: the tiles are identical and fixed.
        <path key={i} d={o.d} fill={fill} transform={`translate(${i * vw} 0)`} />
      ))}
    </svg>
  );
}

/** A gold gradient the previews share, a hint of the foil new ornaments get. */
function FoilGradient() {
  return (
    <svg width="0" height="0" aria-hidden="true" className="absolute">
      <defs>
        <linearGradient id="ornament-foil" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#8A6A2A" />
          <stop offset="0.5" stopColor="#F3E2A0" />
          <stop offset="1" stopColor="#C9A24A" />
        </linearGradient>
      </defs>
    </svg>
  );
}

/** The ornament being dragged, following the pointer. */
function OrnamentGhost() {
  const drag = useOrnamentDrag((s) => s.drag);
  const art = ornament(drag?.id);
  if (!drag || !art) return null;
  return (
    <div
      className="pointer-events-none fixed z-50 flex size-20 items-center justify-center rounded-md bg-panel/90 p-2 shadow-xl ring-2 ring-gold"
      style={{ left: drag.x + 12, top: drag.y + 12, opacity: drag.over ? 0.9 : 0.6 }}
    >
      <OrnamentArt o={art} className="max-h-full max-w-full" />
    </div>
  );
}
