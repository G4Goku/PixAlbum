import type { EventType, StyleFamily } from "@pixalbum/bindings";
import { albumName, type Draft } from "../../lib/albumWizard";

/** Step 3: a style family and the album's name. */
export function WizardStyle({
  styles,
  events,
  draft,
  onChange,
}: {
  styles: readonly StyleFamily[];
  events: readonly EventType[];
  draft: Draft;
  onChange: (patch: Partial<Draft>) => void;
}) {
  return (
    <div className="flex flex-col gap-5">
      <label className="block">
        <span className="font-medium text-sm">Album name</span>
        <input
          value={draft.name}
          onChange={(e) => onChange({ name: e.target.value })}
          maxLength={120}
          placeholder={albumName({ ...draft, name: "" }, events)}
          spellCheck={false}
          className="mt-1.5 w-full rounded-lg border border-line bg-canvas/60 px-3 py-2 text-ink text-sm placeholder:text-dim/80"
        />
      </label>
      <fieldset>
        <legend className="mb-2 text-dim text-xs">
          The style guides templates and Auto Build. You can change it later.
        </legend>
        <div className="grid grid-cols-[repeat(auto-fill,minmax(13rem,1fr))] gap-2">
          {styles.map((s) => (
            <button
              key={s.id}
              type="button"
              aria-pressed={draft.style === s.id}
              onClick={() => onChange({ style: s.id })}
              className={`flex flex-col justify-start rounded-lg border px-3 py-2.5 text-left ${
                draft.style === s.id
                  ? "border-gold bg-gold/10"
                  : "border-line/70 hover:border-mist/40"
              }`}
            >
              <span className="block text-ink text-sm">{s.name}</span>
              <span className="mt-1 block text-dim text-xs leading-snug">{s.look}</span>
            </button>
          ))}
        </div>
      </fieldset>
    </div>
  );
}
