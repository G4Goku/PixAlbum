import type { PhotoSort } from "@pixalbum/bindings";
import { ArrowDown, ArrowUp, Columns2, LayoutGrid, Square, Star } from "lucide-react";
import { useEffect, useState } from "react";
import {
  chipsEmpty,
  type FlagChip,
  LABEL_COLORS,
  LABELS,
  SORTS,
  toggleLabel,
} from "../../lib/filter";
import { THUMB_MAX, THUMB_MIN } from "../../lib/grid";
import { type LibraryView, usePhotos } from "../../store/photos";

const FLAGS: { id: FlagChip; label: string }[] = [
  { id: "any", label: "All" },
  { id: "pick", label: "Picks" },
  { id: "reject", label: "Rejects" },
  { id: "none", label: "Unflagged" },
];

const VIEWS: { id: LibraryView; label: string; key: string; Icon: typeof Square }[] = [
  { id: "grid", label: "Grid", key: "G", Icon: LayoutGrid },
  { id: "loupe", label: "Loupe", key: "Space", Icon: Square },
  { id: "compare", label: "Compare", key: "C", Icon: Columns2 },
];

const quiet = "rounded-md text-dim hover:bg-raised hover:text-ink";
const on = "bg-raised text-ink";

/** Quick filters, the filter box, sort order, thumbnail size and view. */
export function LibraryToolbar() {
  const chips = usePhotos((s) => s.chips);
  const typed = usePhotos((s) => s.typed);
  const sort = usePhotos((s) => s.sort);
  const descending = usePhotos((s) => s.descending);
  const view = usePhotos((s) => s.view);
  const thumbSize = usePhotos((s) => s.thumbSize);
  const photos = usePhotos.getState();

  return (
    <div className="flex flex-wrap items-center gap-x-5 gap-y-2 border-line border-b px-8 pb-3">
      <fieldset className="flex items-center gap-0.5" aria-label="Minimum rating">
        {[1, 2, 3, 4, 5].map((n) => (
          <button
            key={n}
            type="button"
            title={chips.minRating === n ? "Any rating" : `${n} stars or more`}
            aria-pressed={chips.minRating === n}
            onClick={() => photos.setChips({ ...chips, minRating: chips.minRating === n ? 0 : n })}
            className="rounded p-0.5 hover:bg-raised"
          >
            <Star
              className={`size-4 ${n <= chips.minRating ? "fill-gold text-gold" : "text-dim"}`}
              strokeWidth={1.5}
              aria-hidden="true"
            />
          </button>
        ))}
      </fieldset>

      <fieldset className="flex items-center rounded-lg bg-panel p-0.5" aria-label="Flag">
        {FLAGS.map((f) => (
          <button
            key={f.id}
            type="button"
            aria-pressed={chips.flag === f.id}
            onClick={() => photos.setChips({ ...chips, flag: f.id })}
            className={`px-2.5 py-1 text-xs ${quiet} ${chips.flag === f.id ? on : ""}`}
          >
            {f.label}
          </button>
        ))}
      </fieldset>

      <fieldset className="flex items-center gap-1" aria-label="Colour labels">
        {LABELS.map((l) => {
          const active = chips.labels.includes(l);
          return (
            <button
              key={l}
              type="button"
              title={`${l[0]?.toUpperCase()}${l.slice(1)} label`}
              aria-pressed={active}
              onClick={() => photos.setChips(toggleLabel(chips, l))}
              className="grid size-5 place-items-center rounded-full hover:bg-raised"
            >
              <span
                className={`size-3 rounded-full ${active ? "ring-2 ring-ink" : "opacity-55"}`}
                style={{ background: LABEL_COLORS[l] }}
              />
            </button>
          );
        })}
      </fieldset>

      <FilterBox />

      {(!chipsEmpty(chips) || typed) && (
        <button
          type="button"
          onClick={photos.clearFilter}
          className="text-dim text-xs underline-offset-2 hover:text-ink hover:underline"
        >
          Clear
        </button>
      )}

      <div className="ml-auto flex items-center gap-4">
        <div className="flex items-center gap-1">
          <label className="sr-only" htmlFor="photo-sort">
            Sort by
          </label>
          <select
            id="photo-sort"
            value={sort}
            onChange={(e) => photos.setSort(e.target.value as PhotoSort, descending)}
            className="rounded-md border border-line bg-panel px-2 py-1 text-mist text-xs"
          >
            {SORTS.map((s) => (
              <option key={s.id} value={s.id}>
                {s.label}
              </option>
            ))}
          </select>
          <button
            type="button"
            title={descending ? "Descending" : "Ascending"}
            aria-label={descending ? "Sorted descending" : "Sorted ascending"}
            onClick={() => photos.setSort(sort, !descending)}
            className={`p-1 ${quiet}`}
          >
            {descending ? (
              <ArrowDown className="size-4" aria-hidden="true" />
            ) : (
              <ArrowUp className="size-4" aria-hidden="true" />
            )}
          </button>
        </div>

        {view === "grid" && (
          <input
            type="range"
            aria-label="Thumbnail size"
            min={THUMB_MIN}
            max={THUMB_MAX}
            step={8}
            value={thumbSize}
            onChange={(e) => photos.setThumbSize(Number(e.target.value))}
            className="w-24 accent-gold"
          />
        )}

        <fieldset className="flex items-center gap-0.5" aria-label="View">
          {VIEWS.map(({ id, label, key, Icon }) => (
            <button
              key={id}
              type="button"
              title={`${label} (${key})`}
              aria-pressed={view === id}
              onClick={() => (id === "compare" ? photos.openCompare() : photos.setView(id))}
              className={`p-1.5 ${quiet} ${view === id ? on : ""}`}
            >
              <Icon className="size-4" aria-hidden="true" />
              <span className="sr-only">{label}</span>
            </button>
          ))}
        </fieldset>
      </div>
    </div>
  );
}

/** Free filter text in the shared filter language. Applied on Enter or when leaving the box. */
function FilterBox() {
  const typed = usePhotos((s) => s.typed);
  const [draft, setDraft] = useState(typed);
  useEffect(() => setDraft(typed), [typed]);
  const apply = () => usePhotos.getState().setTyped(draft.trim());

  return (
    <input
      type="search"
      aria-label="Filter"
      placeholder="Filter, e.g. keyword:bride rating>=3"
      value={draft}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={apply}
      onKeyDown={(e) => {
        if (e.key === "Enter") apply();
        if (e.key === "Escape") {
          setDraft("");
          usePhotos.getState().setTyped("");
          e.currentTarget.blur();
        }
      }}
      spellCheck={false}
      className="w-72 min-w-40 rounded-md border border-line bg-panel px-2.5 py-1 text-ink text-xs placeholder:text-dim focus:border-gold/60 focus:outline-none"
    />
  );
}
