import type { Album_Serialize as Album } from "@pixalbum/bindings";
import { type KeyboardEvent, type PointerEvent, useMemo, useRef, useState } from "react";
import { nextTile, usage } from "../../../lib/editor/photos";
import { pxaUrl } from "../../../lib/pxa";
import { placePhoto, selectedFrame } from "../../../store/framePhotos";
import { startPhotoDrag } from "../../../store/photoDrag";
import { usePhotoList } from "../../../store/photoList";

type Show = "all" | "picks" | "unused";

const SHOWS: { show: Show; name: string }[] = [
  { show: "all", name: "All" },
  { show: "picks", name: "Picks" },
  { show: "unused", name: "Unused" },
];

const EMPTY: Record<Show, string> = {
  all: "Import photos in the Library to place them here.",
  picks: "No picks yet. Mark your picks in Cull or the Library.",
  unused: "Every photo is in the album.",
};

/** Pointer travel before a press on a photo becomes a drag, in CSS pixels. */
const DRAG_PX = 4;
/** Tiles in a row of the list (its `grid-cols-2`). */
const COLUMNS = 2;

/**
 * The project's photos beside the canvas, picks first. Drag one onto a frame to fill it, or
 * onto empty space for a new frame; click one to fill the selected frame. Each shows how many
 * times the album uses it. The list is one Tab stop; the arrow keys move between photos.
 */
export function PhotosPanel({ album }: { album: Album }) {
  const ids = usePhotoList((s) => s.ids);
  const flag = usePhotoList((s) => s.flag);
  const version = usePhotoList((s) => s.version);
  const error = usePhotoList((s) => s.error);
  const [show, setShow] = useState<Show>("all");
  const [active, setActive] = useState<number | null>(null);
  const used = useMemo(
    () => usage(album.cover ? [...album.spreads, album.cover.spread] : album.spreads),
    [album.spreads, album.cover],
  );

  const lists = useMemo(() => {
    const picks = ids.filter((id) => flag.get(id) === 1);
    const rest = ids.filter((id) => (flag.get(id) ?? 0) === 0);
    const rejects = ids.filter((id) => flag.get(id) === -1);
    return {
      all: [...picks, ...rest, ...rejects],
      picks,
      unused: [...picks, ...rest].filter((id) => !used.has(id)),
    };
  }, [ids, flag, used]);
  const list = lists[show];
  const tabStop = active !== null && list.includes(active) ? active : list[0];

  // Arrow keys move the focus between photos; the editor's nudging waits meanwhile.
  const onKeyDown = (e: KeyboardEvent<HTMLUListElement>) => {
    const tiles = [...e.currentTarget.querySelectorAll<HTMLButtonElement>("button")];
    const at = tiles.indexOf(document.activeElement as HTMLButtonElement);
    if (at < 0) return;
    const to = nextTile(e.key, at, tiles.length, COLUMNS);
    if (to === null) return;
    e.preventDefault();
    e.stopPropagation();
    tiles[to]?.focus();
  };

  return (
    <>
      <div role="radiogroup" aria-label="Show" className="mx-3 mt-2 flex rounded-lg bg-panel p-0.5">
        {SHOWS.map(({ show: s, name }) => (
          // biome-ignore lint/a11y/useSemanticElements: a segmented control, styled as one row.
          <button
            key={s}
            type="button"
            role="radio"
            aria-checked={show === s}
            onClick={() => setShow(s)}
            className={`flex-1 rounded-md py-1 text-xs ${
              show === s ? "bg-raised text-ink" : "text-dim hover:text-mist"
            }`}
          >
            {name}
          </button>
        ))}
      </div>
      {error ? (
        <p className="px-3 pt-4 text-dim text-xs">The photos could not be listed: {error}</p>
      ) : list.length === 0 ? (
        <p className="px-3 pt-4 text-dim text-xs">{EMPTY[show]}</p>
      ) : (
        <ul
          aria-label="Photos"
          onKeyDown={onKeyDown}
          className="mt-2 grid min-h-0 flex-1 auto-rows-min grid-cols-2 gap-1.5 overflow-y-auto px-3 pb-3"
        >
          {list.map((id) => (
            <PhotoThumb
              key={id}
              id={id}
              src={`${pxaUrl("t", id)}?v=${version.get(id) ?? 0}`}
              uses={used.get(id) ?? 0}
              pick={flag.get(id) === 1}
              reject={flag.get(id) === -1}
              tabbable={id === tabStop}
              onFocus={() => setActive(id)}
            />
          ))}
        </ul>
      )}
    </>
  );
}

function PhotoThumb({
  id,
  src,
  uses,
  pick,
  reject,
  tabbable,
  onFocus,
}: {
  id: number;
  src: string;
  uses: number;
  pick: boolean;
  reject: boolean;
  /** The list's one Tab stop. */
  tabbable: boolean;
  onFocus: () => void;
}) {
  const press = useRef<{ x: number; y: number } | null>(null);
  const dragged = useRef(false);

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
    startPhotoDrag(id, null, e.clientX, e.clientY);
  };
  const place = () => {
    if (dragged.current) return;
    const frame = selectedFrame();
    if (frame) void placePhoto(id, frame);
  };
  const usedText = uses === 0 ? null : uses === 1 ? "Used" : `Used ×${uses}`;

  return (
    <li className="[contain-intrinsic-size:88px] [content-visibility:auto]">
      <button
        type="button"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={() => {
          press.current = null;
        }}
        onClick={place}
        onFocus={onFocus}
        tabIndex={tabbable ? 0 : -1}
        title={`Drag onto the spread, or click to put it in the selected frame${
          reject ? " (rejected)" : ""
        }`}
        // The ring is drawn inside: the tile's content-visibility clips anything outside it.
        className={`relative block aspect-square w-full touch-none overflow-hidden rounded-md bg-panel focus-visible:outline-offset-[-2px] ${
          reject ? "opacity-40" : ""
        }`}
      >
        <img
          src={src}
          alt=""
          draggable={false}
          loading="lazy"
          decoding="async"
          className="size-full object-cover"
        />
        {pick && (
          <span
            title="Pick"
            className="absolute bottom-1 left-1 size-2 rounded-full bg-gold ring-1 ring-canvas"
          />
        )}
        {usedText && (
          <span className="absolute top-1 right-1 rounded bg-canvas/85 px-1 py-px text-[10px] text-ink">
            {usedText}
          </span>
        )}
      </button>
    </li>
  );
}
