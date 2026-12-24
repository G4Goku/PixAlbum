import type { AlbumView_Serialize as AlbumView } from "@pixalbum/bindings";
import { Plus } from "lucide-react";
import { Fragment, useEffect } from "react";
import { spreadAspect } from "../../lib/album";
import { useAlbum } from "../../store/album";
import { useEditor } from "../../store/editor";
import { SpreadShape } from "./SpreadShape";
import { useSpreadDrag } from "./useSpreadDrag";

/** Spread height in pixels; very wide sheets get a little less so more fit a row. */
function spreadHeight(aspect: number): number {
  return aspect >= 2.6 ? 112 : 136;
}

/** Every spread of the album, in order: select, drag to reorder, add at the end, double-click to edit. */
export function SpreadGrid({ view }: { view: AlbumView }) {
  const selection = useAlbum((s) => s.selection);
  const cursor = useAlbum((s) => s.cursor);
  const select = useAlbum((s) => s.select);
  const clearSelection = useAlbum((s) => s.clearSelection);
  const drop = useAlbum((s) => s.drop);
  const addSpread = useAlbum((s) => s.addSpread);
  const openSpread = useEditor((s) => s.openSpread);
  const { preset, spreads } = view.album;
  const order = spreads.map((s) => s.id);
  const aspect = spreadAspect(preset);
  const height = spreadHeight(aspect);
  const { drag, pressSpread, area, takeDragged } = useSpreadDrag(
    order,
    selection,
    (id) => select(id, "only"),
    (ids, gap) => void drop(ids, gap),
  );

  useEffect(() => {
    if (cursor === null) return;
    document
      .querySelector(`[data-spread-id="${cursor}"]`)
      ?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [cursor]);

  const mark = <DropMark height={height} />;

  return (
    // biome-ignore lint/a11y/useKeyWithClickEvents: keys work page-wide (useDesignKeys); a click on the gaps clears the selection
    <div
      role="listbox"
      aria-label="Spreads"
      aria-multiselectable="true"
      onClick={(e) => {
        if (e.target === e.currentTarget && !takeDragged()) clearSelection();
      }}
      className={`flex flex-wrap content-start items-start gap-x-6 gap-y-7 px-8 pt-2 pb-28 ${
        drag ? "cursor-grabbing" : ""
      }`}
      {...area}
    >
      {spreads.map((spread, i) => {
        const selected = selection.includes(spread.id);
        const moving = drag?.ids.includes(spread.id) ?? false;
        const bg = spread.background;
        // The base colour of any background: a gradient starts from its first.
        const color = bg.kind === "gradient" ? bg.from : bg.color;
        return (
          <Fragment key={spread.id}>
            {drag?.gap === i && mark}
            {/* biome-ignore lint/a11y/useKeyWithClickEvents: arrows, Shift and Ctrl+A select through useDesignKeys */}
            <div
              role="option"
              aria-selected={selected}
              aria-label={`Spread ${i + 1}`}
              tabIndex={-1}
              data-spread-index={i}
              data-spread-id={spread.id}
              onPointerDown={(e) => pressSpread(e, spread.id)}
              onClick={(e) => {
                if (takeDragged()) return;
                select(
                  spread.id,
                  e.shiftKey ? "range" : e.ctrlKey || e.metaKey ? "toggle" : "only",
                );
              }}
              onDoubleClick={() => openSpread(spread.id)}
              className={`group flex select-none flex-col gap-2 outline-none ${moving ? "opacity-40" : ""}`}
            >
              <div
                className={`rounded-[4px] p-[5px] transition-shadow duration-100 motion-reduce:transition-none ${
                  selected
                    ? "shadow-[0_0_0_2px_var(--color-gold)]"
                    : "group-hover:shadow-[0_0_0_1px_var(--color-line)]"
                } ${cursor === spread.id && selected ? "bg-gold/10" : ""}`}
              >
                <SpreadShape
                  aspect={aspect}
                  pages={preset.pagesPerSpread}
                  background={color}
                  height={height}
                />
              </div>
              <span className={`px-1.5 text-xs tabular-nums ${selected ? "text-ink" : "text-dim"}`}>
                {i + 1}
              </span>
            </div>
          </Fragment>
        );
      })}
      {drag?.gap === spreads.length && mark}
      <button
        type="button"
        data-spread-end=""
        onClick={() => void addSpread()}
        className="flex flex-col items-center justify-center gap-1.5 rounded-[4px] border border-line border-dashed text-dim text-xs hover:border-mist/60 hover:text-mist"
        style={{ height: height + 10, width: Math.round(height * aspect) + 10 }}
      >
        <Plus className="size-5" strokeWidth={1.5} aria-hidden="true" />
        Add spread
      </button>
    </div>
  );
}

/** Where dragged spreads will land. */
function DropMark({ height }: { height: number }) {
  return (
    <div
      aria-hidden="true"
      className="-mx-[13px] w-[2px] self-start rounded-full bg-gold"
      style={{ height: height + 10 }}
    />
  );
}
