import type { Preset_Serialize as Preset, Spread_Serialize as Spread } from "@pixalbum/bindings";
import { Minus, Plus, Shuffle } from "lucide-react";
import { useEffect, useMemo } from "react";
import {
  cardColumns,
  cardOf,
  frameCount,
  layoutFrames,
  MAX_BLANK,
  PAGE_SIZE,
  pageOf,
  suggestionKey,
} from "../../../lib/layouts";
import {
  applyLayout,
  loadLayouts,
  removeLayout,
  saveLayout,
  useLayouts,
} from "../../../store/layouts";
import { LayoutCard } from "./LayoutCard";

const BUTTON =
  "flex items-center gap-1.5 rounded-lg px-2 py-1.5 text-mist text-xs hover:bg-raised hover:text-ink disabled:cursor-not-allowed disabled:opacity-40 disabled:hover:bg-transparent";
const STEP =
  "rounded-lg p-1.5 text-mist hover:bg-raised hover:text-ink disabled:cursor-not-allowed disabled:opacity-40";

/**
 * The Layouts tab: layouts that suit the spread's photos, best first, eight at a time. One click
 * lays the spread out (one undo step); text, shapes and locked frames stay where they are.
 */
export function LayoutsPanel({ preset, spread }: { preset: Preset; spread: Spread }) {
  const frames = useMemo(() => layoutFrames(spread.elements), [spread.elements]);
  const count = useLayouts((s) => s.count);
  const setCount = useLayouts((s) => s.setCount);
  const items = useLayouts((s) => (s.spread === spread.id ? s.items : null));
  const error = useLayouts((s) => s.error);
  const page = useLayouts((s) => s.page);
  const shuffle = useLayouts((s) => s.shuffle);
  const busy = useLayouts((s) => s.busy);
  const key = suggestionKey(spread.elements, count);
  const blank = frames.length === 0;

  useEffect(() => {
    void loadLayouts(spread.id, key);
  }, [spread.id, key]);

  const shown = useMemo(() => pageOf(items ?? [], page), [items, page]);

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3 p-4">
      <div className="flex items-center justify-between">
        <p className="text-ink text-sm">{blank ? "No photo frames" : frameCount(frames)}</p>
        <button
          type="button"
          onClick={shuffle}
          disabled={(items?.length ?? 0) <= PAGE_SIZE}
          title="Show other layouts"
          className={BUTTON}
        >
          <Shuffle className="size-3.5" aria-hidden="true" />
          Shuffle
        </button>
      </div>
      {blank && (
        <div className="flex items-center justify-between">
          <span className="text-dim text-xs">Frames to add</span>
          <div className="flex items-center gap-1">
            <button
              type="button"
              onClick={() => setCount(count - 1)}
              disabled={count <= 1}
              aria-label="Fewer frames"
              className={STEP}
            >
              <Minus className="size-3.5" aria-hidden="true" />
            </button>
            <span className="w-6 text-center text-ink text-sm tabular-nums" aria-live="polite">
              {count}
            </span>
            <button
              type="button"
              onClick={() => setCount(count + 1)}
              disabled={count >= MAX_BLANK}
              aria-label="More frames"
              className={STEP}
            >
              <Plus className="size-3.5" aria-hidden="true" />
            </button>
          </div>
        </div>
      )}
      <div className="-mx-1 min-h-0 flex-1 overflow-y-auto">
        {items === null ? (
          <p className="px-1 text-dim text-xs">Finding layouts…</p>
        ) : shown.length === 0 ? (
          <p className="px-1 text-dim text-xs">
            {error ?? "No layout keeps these photos sharp enough to print. Try fewer frames."}
          </p>
        ) : (
          <ul
            aria-label="Suggested layouts"
            className={`grid gap-1 ${cardColumns(preset) === 1 ? "grid-cols-1" : "grid-cols-2"}`}
          >
            {shown.map((item) => (
              <li key={item.id}>
                <LayoutCard
                  item={item}
                  card={cardOf(item, preset)}
                  current={spread.template === item.id}
                  busy={busy}
                  onApply={() => void applyLayout(item.id)}
                  onRemove={item.saved ? () => void removeLayout(item.id) : undefined}
                />
              </li>
            ))}
          </ul>
        )}
      </div>
      <button
        type="button"
        onClick={() => void saveLayout()}
        disabled={blank || busy}
        title="Keep these frames as a layout of your own, offered for spreads with as many photos"
        className={`${BUTTON} justify-center border border-line`}
      >
        Save as layout
      </button>
    </div>
  );
}
