import type { PhotoColumns } from "@pixalbum/bindings";
import { useVirtualizer } from "@tanstack/react-virtual";
import { useEffect, useRef } from "react";
import { fitBox } from "../../lib/grid";
import { usePhotos } from "../../store/photos";
import { PhotoImage } from "./PhotoImage";
import { usePrioritize } from "./usePrioritize";

const ITEM = 76;
const THUMB = 64;

/** A strip of the listed photos under the loupe; the focused one stays centred. */
export function Filmstrip({ list }: { list: PhotoColumns }) {
  const selection = usePhotos((s) => s.selection);
  const index = usePhotos((s) => s.index);
  const scrollRef = useRef<HTMLDivElement>(null);
  const virtualizer = useVirtualizer({
    horizontal: true,
    count: list.ids.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => ITEM,
    overscan: 8,
  });

  const at = selection.focus === null ? undefined : index.get(selection.focus);
  useEffect(() => {
    if (at !== undefined) virtualizer.scrollToIndex(at, { align: "center" });
  }, [at, virtualizer]);

  const items = virtualizer.getVirtualItems();
  // Thumbnails in the strip that are still being made go first.
  const waiting = items
    .filter((it) => (list.state[it.index] ?? 0) < 3)
    .map((it) => list.ids[it.index] as number);
  usePrioritize(waiting);

  return (
    <div
      ref={scrollRef}
      role="listbox"
      aria-label="Filmstrip"
      aria-orientation="horizontal"
      className="h-[5.5rem] shrink-0 overflow-x-auto overflow-y-hidden border-line border-t bg-panel [scrollbar-width:thin]"
    >
      <div className="relative h-full" style={{ width: virtualizer.getTotalSize() }}>
        {items.map((it) => {
          const id = list.ids[it.index] as number;
          const focused = selection.focus === id;
          const selected = selection.ids.has(id);
          const box = fitBox(list.aspect[it.index] ?? 1500, THUMB);
          return (
            <div
              key={id}
              role="option"
              aria-selected={selected}
              tabIndex={-1}
              onMouseDown={(e) => {
                if (e.button !== 0) return;
                usePhotos
                  .getState()
                  .click(id, { range: e.shiftKey, toggle: e.ctrlKey || e.metaKey });
              }}
              className={`absolute top-1.5 flex h-[4.75rem] items-center justify-center rounded ${
                focused
                  ? "bg-raised outline-2 outline-gold -outline-offset-2"
                  : selected
                    ? "bg-raised"
                    : "hover:bg-raised/60"
              }`}
              style={{ left: it.start + 2, width: ITEM - 4 }}
            >
              <div
                style={box}
                className={`relative overflow-hidden bg-line/40 ${list.flag[it.index] === -1 ? "opacity-40" : ""}`}
              >
                <PhotoImage
                  id={id}
                  state={list.state[it.index] ?? 0}
                  image="t"
                  className="absolute inset-0 size-full object-contain"
                />
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
