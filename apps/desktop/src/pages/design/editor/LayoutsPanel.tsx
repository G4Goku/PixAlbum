import type { Preset_Serialize as Preset, Spread_Serialize as Spread } from "@pixalbum/bindings";
import { Minus, Plus, Shuffle } from "lucide-react";
import { useEffect, useMemo } from "react";
import {
  cardColumns,
  cardOf,
  frameCount,
  type LayoutList,
  layoutFrames,
  listKey,
  MAX_BLANK,
  ownPageColor,
  PAGE_SIZE,
  pageOf,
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

const NO_LAYOUT = "No layout keeps these photos sharp enough to print. Try fewer frames.";
const NO_DESIGN =
  "No album design holds these photos sharp enough to print. Designs are for two-page spreads.";

const designCount = (n: number) => (n === 1 ? "1 design" : `${n} designs`);

const LISTS: { list: LayoutList; name: string; hint: string }[] = [
  { list: "suggested", name: "Suggested", hint: "Layouts that suit this spread's photos" },
  {
    list: "designs",
    name: "Album designs",
    hint: "Spreads from finished albums, to fill yourself",
  },
];

/**
 * The Layouts tab: layouts that suit the spread's photos, best first, eight at a time, or every
 * album design with room for them. One click lays the spread out (one undo step); text, shapes
 * and locked frames stay where they are.
 */
export function LayoutsPanel({ preset, spread }: { preset: Preset; spread: Spread }) {
  const frames = useMemo(() => layoutFrames(spread.elements), [spread.elements]);
  const list = useLayouts((s) => s.list);
  const setList = useLayouts((s) => s.setList);
  const count = useLayouts((s) => s.count);
  const setCount = useLayouts((s) => s.setCount);
  const items = useLayouts((s) => (s.spread === spread.id ? s.items : null));
  const error = useLayouts((s) => s.error);
  const page = useLayouts((s) => s.page);
  const shuffle = useLayouts((s) => s.shuffle);
  const busy = useLayouts((s) => s.busy);
  const look = useLayouts((s) => s.look);
  const setLook = useLayouts((s) => s.setLook);
  const key = listKey(list, spread.elements, count, look);
  const blank = frames.length === 0;
  const designs = list === "designs";

  useEffect(() => {
    void loadLayouts(spread.id, key);
  }, [spread.id, key]);

  const shown = useMemo(
    () => (designs ? (items ?? []) : pageOf(items ?? [], page)),
    [designs, items, page],
  );

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3 p-4">
      <fieldset
        aria-label="Layouts to show"
        className="flex min-w-0 rounded-lg border border-line p-0.5"
      >
        {LISTS.map((l) => (
          <button
            key={l.list}
            type="button"
            aria-pressed={list === l.list}
            title={l.hint}
            onClick={() => setList(l.list)}
            className="flex-1 whitespace-nowrap rounded-md px-2 py-1 text-mist text-xs hover:text-ink aria-pressed:bg-raised aria-pressed:text-ink"
          >
            {l.name}
          </button>
        ))}
      </fieldset>
      <div className="flex min-h-7 items-center justify-between">
        <p className="text-ink text-sm">{blank ? "No photo frames" : frameCount(frames)}</p>
        {designs ? (
          items !== null && (
            <span className="shrink-0 text-dim text-xs">{designCount(items.length)}</span>
          )
        ) : (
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
        )}
      </div>
      {designs && (
        <label
          className="flex items-center justify-between text-mist text-xs"
          title="Off places only the photo frames, in the album's own style"
        >
          With colours, effects and word places
          <input
            type="checkbox"
            checked={look}
            onChange={(e) => setLook(e.target.checked)}
            className="size-4 accent-gold"
          />
        </label>
      )}
      {blank && !designs && (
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
          <p className="px-1 text-dim text-xs">{error ?? (designs ? NO_DESIGN : NO_LAYOUT)}</p>
        ) : (
          <ul
            aria-label={designs ? "Album designs" : "Suggested layouts"}
            className={`grid gap-1 ${cardColumns(preset) === 1 ? "grid-cols-1" : "grid-cols-2"}`}
          >
            {shown.map((item) => (
              <li key={item.id}>
                <LayoutCard
                  item={item}
                  card={cardOf(item, preset, designs && look ? ownPageColor(spread) : null)}
                  current={spread.template === item.id}
                  busy={busy}
                  design={designs}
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
