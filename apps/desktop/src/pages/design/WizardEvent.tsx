import type { EventType } from "@pixalbum/bindings";
import { Search } from "lucide-react";
import { useState } from "react";
import { filterEvents, OTHER_EVENT } from "../../lib/albumWizard";

/** Step 1: the event, by group, with a search box. Double-click picks and moves on. */
export function WizardEvent({
  events,
  selected,
  onPick,
  onChoose,
}: {
  events: readonly EventType[];
  selected: string | null;
  onPick: (id: string) => void;
  onChoose: (id: string) => void;
}) {
  const [query, setQuery] = useState("");
  const groups = filterEvents(events, query);

  return (
    <div>
      <label className="relative block">
        <span className="sr-only">Search events</span>
        <Search
          className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-dim"
          aria-hidden="true"
        />
        <input
          // biome-ignore lint/a11y/noAutofocus: the first field of a dialog the user just opened.
          autoFocus
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Wedding, birthday, baptism…"
          spellCheck={false}
          className="w-full rounded-lg border border-line bg-canvas/60 py-2 pr-3 pl-9 text-ink text-sm placeholder:text-dim/70"
        />
      </label>
      {groups.length === 0 && (
        <p className="mt-6 text-dim text-sm">
          No event matches “{query.trim()}”.{" "}
          <button
            type="button"
            onClick={() => onChoose(OTHER_EVENT)}
            className="text-mist underline underline-offset-2 hover:text-ink"
          >
            Use Other event
          </button>
        </p>
      )}
      <div className="mt-4 flex flex-col gap-5">
        {groups.map(([group, list]) => (
          <fieldset key={group}>
            <legend className="mb-2 text-dim text-xs">{group}</legend>
            <div className="grid grid-cols-[repeat(auto-fill,minmax(13.5rem,1fr))] gap-1.5">
              {list.map((e) => (
                <button
                  key={e.id}
                  type="button"
                  aria-pressed={selected === e.id}
                  onClick={() => onPick(e.id)}
                  onDoubleClick={() => onChoose(e.id)}
                  className={`truncate rounded-lg border px-3 py-2 text-left text-sm ${
                    selected === e.id
                      ? "border-gold bg-gold/10 text-ink"
                      : "border-line/70 text-mist hover:border-mist/40 hover:text-ink"
                  }`}
                >
                  {e.name}
                </button>
              ))}
            </div>
          </fieldset>
        ))}
      </div>
    </div>
  );
}
