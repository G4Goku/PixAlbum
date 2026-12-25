import type { PhotoColumns } from "@pixalbum/bindings";
import { useVirtualizer } from "@tanstack/react-virtual";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef } from "react";
import { GRID_GAP, gridLayout, idsInRows } from "../../lib/grid";
import { usePhotos } from "../../store/photos";
import { PhotoTile } from "./PhotoTile";
import { usePrioritize } from "./usePrioritize";
import { useWidth } from "./useWidth";

/** The project's photos as a virtual grid: only the rows on screen exist in the page. With
 * `checks`, tiles show the photo checks (the Cull page). */
export function PhotoGrid({ list, checks = false }: { list: PhotoColumns; checks?: boolean }) {
  const selection = usePhotos((s) => s.selection);
  const index = usePhotos((s) => s.index);
  const thumbSize = usePhotos((s) => s.thumbSize);
  const scrollRef = useRef<HTMLDivElement>(null);
  const width = useWidth(scrollRef);
  const count = list.ids.length;
  const { columns, cell, rows } = gridLayout(width, thumbSize, count);

  useEffect(() => usePhotos.getState().setColumns(columns), [columns]);

  const virtualizer = useVirtualizer({
    count: rows,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => cell + GRID_GAP,
    overscan: 4,
  });

  // Row height follows the cell size (slider, window width).
  useLayoutEffect(() => {
    void cell;
    virtualizer.measure();
  }, [cell, virtualizer]);

  // Keep the keyboard focus on screen.
  const focusRow = selection.focus === null ? null : index.get(selection.focus);
  useEffect(() => {
    if (focusRow !== undefined && focusRow !== null) {
      virtualizer.scrollToIndex(Math.floor(focusRow / columns), { align: "auto" });
    }
  }, [focusRow, columns, virtualizer]);

  const rowsOnScreen = virtualizer.getVirtualItems();
  const first = rowsOnScreen[0]?.index ?? 0;
  const last = rowsOnScreen[rowsOnScreen.length - 1]?.index ?? -1;
  const waiting = useMemo(() => {
    const start = first * columns;
    return idsInRows(list.ids, columns, first, last).filter(
      (_, k) => (list.state[start + k] ?? 0) < 3,
    );
  }, [list, columns, first, last]);
  usePrioritize(waiting);
  const missing = useMemo(() => new Set(list.missing), [list]);

  const onPress = useCallback((id: number, e: React.MouseEvent) => {
    usePhotos.getState().click(id, { range: e.shiftKey, toggle: e.ctrlKey || e.metaKey });
  }, []);
  const onOpen = useCallback((id: number) => {
    const photos = usePhotos.getState();
    photos.jump(id, false);
    photos.setView("loupe");
  }, []);

  return (
    <div
      ref={scrollRef}
      role="listbox"
      aria-label="Photos"
      aria-multiselectable="true"
      tabIndex={0}
      aria-activedescendant={selection.focus === null ? undefined : `photo-${selection.focus}`}
      className="min-h-0 flex-1 overflow-y-auto px-8 pt-1 pb-8"
    >
      {width > 0 && (
        <div className="relative" style={{ height: virtualizer.getTotalSize() }}>
          {rowsOnScreen.map((row) => {
            const start = row.index * columns;
            const end = Math.min(start + columns, count);
            const cells = [];
            for (let i = start; i < end; i++) {
              const id = list.ids[i] as number;
              cells.push(
                <PhotoTile
                  key={id}
                  id={id}
                  aspect={list.aspect[i] ?? 1500}
                  rating={list.rating[i] ?? 0}
                  flag={list.flag[i] ?? 0}
                  label={list.label[i] ?? 0}
                  state={list.state[i] ?? 0}
                  missing={missing.has(id)}
                  checks={
                    checks
                      ? {
                          score: list.score[i] ?? 255,
                          issues: list.issues[i] ?? 0,
                          best: list.group[i] === id,
                        }
                      : null
                  }
                  cell={cell}
                  selected={selection.ids.has(id)}
                  focused={selection.focus === id}
                  onPress={onPress}
                  onOpen={onOpen}
                />,
              );
            }
            return (
              <div
                key={row.key}
                className="absolute inset-x-0 top-0 flex"
                style={{ transform: `translateY(${row.start}px)`, height: cell, gap: GRID_GAP }}
              >
                {cells}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
