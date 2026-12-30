import type { Element_Serialize as Element } from "@pixalbum/bindings";
import {
  ChevronDown,
  ChevronRight,
  Circle,
  Eye,
  EyeOff,
  Group,
  ImageIcon,
  Lock,
  LockOpen,
  Minus,
  Sparkle,
  Square,
  Type,
} from "lucide-react";
import { type PointerEvent, useMemo, useRef, useState } from "react";
import {
  type DropSpot,
  dropSpot,
  type LayerRow,
  layerRows,
  refOf,
} from "../../../lib/editor/layers";
import { ornamentName } from "../../../lib/editor/ornaments";
import { pxaUrl } from "../../../lib/pxa";
import { useElements } from "../../../store/elements";
import { moveLayer, selectLayer, toggleFlag, useLayers } from "../../../store/layers";
import { usePhotoList } from "../../../store/photoList";

/** Row height in CSS pixels; drops are worked out from it. */
const ROW = 30;
/** Pointer travel before a press on a row becomes a drag, in CSS pixels. */
const DRAG_PX = 4;

const ICON_BUTTON = "rounded p-1 text-dim hover:bg-raised hover:text-ink focus-visible:opacity-100";

function layerName(e: Element): string {
  if (e.kind === "photo") return e.photo ? "Photo" : "Empty frame";
  if (e.kind === "text") {
    const words = e.text.split("\n")[0]?.trim() || "Empty text box";
    return e.sample ? `${words} (sample)` : words;
  }
  if (e.shape === "ornament") return ornamentName(e.ornament);
  return e.shape === "line" ? "Line" : e.shape === "ellipse" ? "Ellipse" : "Rectangle";
}

interface Drag {
  from: number;
  spot: DropSpot | null;
}

/**
 * The open spread's elements, front first, with groups that open to show their members. Click
 * to select (Shift or Ctrl adds), drag to restack, and hide or lock from the row. Locked and
 * hidden elements are selected here, since the canvas passes them by.
 */
export function LayersPanel({ elements }: { elements: readonly Element[] }) {
  const open = useLayers((s) => s.open);
  const toggleOpen = useLayers((s) => s.toggleOpen);
  const selection = useElements((s) => s.selection);
  const version = usePhotoList((s) => s.version);
  const rows = useMemo(() => layerRows(elements, open), [elements, open]);
  const byId = useMemo(() => new Map(elements.map((e) => [e.id, e])), [elements]);
  const chosen = useMemo(() => new Set(selection), [selection]);
  const list = useRef<HTMLUListElement>(null);
  const dragged = useRef(false);
  const [drag, setDrag] = useState<Drag | null>(null);

  if (rows.length === 0) {
    return (
      <p className="px-3 pt-4 text-dim text-xs">
        Nothing on this spread yet. Drag in a photo, or add a frame (K), text (T) or a shape.
      </p>
    );
  }

  const ids = (row: LayerRow) => (row.kind === "group" ? row.ids : [row.id]);
  const members = (row: LayerRow) => ids(row).flatMap((id) => byId.get(id) ?? []);

  // A press drags once it moves; window listeners follow it outside the list.
  const press = (e: PointerEvent<HTMLButtonElement>, index: number) => {
    if (e.button !== 0) return;
    dragged.current = false;
    const startY = e.clientY;
    let current: Drag | null = null;
    const move = (m: globalThis.PointerEvent) => {
      if (!current && Math.abs(m.clientY - startY) < DRAG_PX) return;
      const box = list.current?.getBoundingClientRect();
      if (!box || !list.current) return;
      const y = m.clientY - box.top + list.current.scrollTop;
      const over = Math.min(rows.length - 1, Math.max(0, Math.floor(y / ROW)));
      const row = rows[index] as LayerRow;
      current = { from: index, spot: dropSpot(rows, row, over, y - over * ROW > ROW / 2) };
      setDrag(current);
    };
    const up = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", up);
      if (!current) return;
      dragged.current = true;
      setDrag(null);
      const { spot } = current;
      if (spot) void moveLayer(refOf(rows[index] as LayerRow), spot.target, spot.side);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", up);
  };

  return (
    <ul
      ref={list}
      aria-label="Layers, front first"
      className="relative mt-2 min-h-0 flex-1 overflow-y-auto px-1.5 pb-3"
    >
      {rows.map((row, index) => {
        const els = members(row);
        const first = els[0];
        if (!first) return null;
        const selected = ids(row).every((id) => chosen.has(id));
        const hidden = els.every((e) => e.hidden);
        const locked = els.every((e) => e.locked);
        const member = row.kind === "element" && row.group !== null;
        const name = row.kind === "group" ? `Group of ${row.ids.length}` : layerName(first);
        return (
          <li
            key={row.kind === "group" ? `g${row.group}` : row.id}
            style={{ height: ROW }}
            className={`group flex items-center gap-1 rounded-md pr-1 ${member ? "pl-5" : "pl-1"} ${
              selected ? "bg-raised" : "hover:bg-panel"
            } ${drag?.from === index ? "opacity-50" : ""}`}
          >
            {row.kind === "group" ? (
              <button
                type="button"
                onClick={() => toggleOpen(row.group)}
                aria-label={open.has(row.group) ? "Close the group" : "Open the group"}
                aria-expanded={open.has(row.group)}
                className={ICON_BUTTON}
              >
                {open.has(row.group) ? (
                  <ChevronDown className="size-3.5" aria-hidden="true" />
                ) : (
                  <ChevronRight className="size-3.5" aria-hidden="true" />
                )}
              </button>
            ) : (
              <span className="w-1" aria-hidden="true" />
            )}
            <button
              type="button"
              onPointerDown={(e) => press(e, index)}
              onClick={(e) => {
                if (dragged.current) {
                  dragged.current = false;
                  return;
                }
                selectLayer(row, e.shiftKey || e.ctrlKey || e.metaKey);
              }}
              aria-pressed={selected}
              className={`flex min-w-0 flex-1 touch-none items-center gap-2 text-left text-sm ${
                hidden ? "text-dim" : selected ? "text-ink" : "text-mist"
              }`}
            >
              <LayerIcon row={row} element={first} version={version} />
              <span className="truncate">{name}</span>
            </button>
            <button
              type="button"
              onClick={() => void toggleFlag("locked", ids(row))}
              title={locked ? "Unlock (Ctrl+Shift+L)" : "Lock (Ctrl+Shift+L)"}
              aria-label={locked ? `Unlock ${name}` : `Lock ${name}`}
              aria-pressed={locked}
              className={`${ICON_BUTTON} ${locked ? "" : "opacity-0 group-hover:opacity-100"}`}
            >
              {locked ? (
                <Lock className="size-3.5" aria-hidden="true" />
              ) : (
                <LockOpen className="size-3.5" aria-hidden="true" />
              )}
            </button>
            <button
              type="button"
              onClick={() => void toggleFlag("hidden", ids(row))}
              title={hidden ? "Show (Ctrl+Shift+H)" : "Hide (Ctrl+Shift+H)"}
              aria-label={hidden ? `Show ${name}` : `Hide ${name}`}
              aria-pressed={hidden}
              className={`${ICON_BUTTON} ${hidden ? "" : "opacity-0 group-hover:opacity-100"}`}
            >
              {hidden ? (
                <EyeOff className="size-3.5" aria-hidden="true" />
              ) : (
                <Eye className="size-3.5" aria-hidden="true" />
              )}
            </button>
          </li>
        );
      })}
      {drag?.spot && (
        <div
          aria-hidden="true"
          className="pointer-events-none absolute right-1.5 left-1.5 h-0.5 rounded bg-gold"
          style={{ top: drag.spot.gap * ROW - 1 }}
        />
      )}
    </ul>
  );
}

function LayerIcon({
  row,
  element,
  version,
}: {
  row: LayerRow;
  element: Element;
  version: ReadonlyMap<number, number>;
}) {
  const icon = "size-4 shrink-0";
  if (row.kind === "group") return <Group className={icon} aria-hidden="true" />;
  if (element.kind === "photo" && element.photo) {
    const id = element.photo.id;
    return (
      <img
        src={`${pxaUrl("t", id)}?v=${version.get(id) ?? 0}`}
        alt=""
        draggable={false}
        className="size-5 shrink-0 rounded-sm object-cover"
      />
    );
  }
  if (element.kind === "photo") return <ImageIcon className={icon} aria-hidden="true" />;
  if (element.kind === "text") return <Type className={icon} aria-hidden="true" />;
  if (element.shape === "line") return <Minus className={icon} aria-hidden="true" />;
  if (element.shape === "ellipse") return <Circle className={icon} aria-hidden="true" />;
  if (element.shape === "ornament") return <Sparkle className={icon} aria-hidden="true" />;
  return <Square className={icon} aria-hidden="true" />;
}
