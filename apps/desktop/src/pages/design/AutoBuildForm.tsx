import type { BuildDesigns, BuildPhotos, Pacing } from "@pixalbum/bindings";
import { Choice, Field, Section } from "../../components/Choice";
import { fillTitle, MAX_BUILD_SPREADS, titleFields } from "../../lib/autoBuild";
import { useAutoBuild } from "../../store/autoBuild";

const PHOTOS: { value: BuildPhotos; label: string; title: string }[] = [
  {
    value: "auto",
    label: "Auto",
    title: "The picks, or every photo not rejected when none is picked",
  },
  { value: "picks", label: "Picks", title: "Only photos flagged as picks" },
  { value: "notRejected", label: "Not rejected", title: "Every photo except rejects" },
];

const STARS = [0, 1, 2, 3, 4, 5].map((n) => ({
  value: n,
  label: n === 0 ? "Any" : n === 5 ? "5" : `${n}+`,
  title: n === 0 ? "Any rating" : `${n} stars and up`,
}));

const PACING: { value: Pacing | "auto"; label: string; title: string }[] = [
  { value: "auto", label: "Auto", title: "The blueprint's pacing, else the style's" },
  { value: "airy", label: "Airy", title: "2–3 photos a spread" },
  { value: "balanced", label: "Balanced", title: "4–6 photos a spread" },
  { value: "dense", label: "Dense", title: "7–10 photos a spread" },
];

const DESIGNS: { value: BuildDesigns; label: string; title: string }[] = [
  {
    value: "auto",
    label: "Auto",
    title: "Creative for weddings and fashion, mixed for other events",
  },
  { value: "creative", label: "Creative", title: "An album design on nearly every spread" },
  { value: "mixed", label: "Mixed", title: "Album designs and plain layouts take turns" },
  { value: "simple", label: "Simple", title: "Plain layouts only" },
];

const input =
  "w-full min-w-0 rounded-lg border border-line bg-canvas/60 px-3 py-1.5 text-ink text-sm placeholder:text-dim";

/** The Auto Build choices: which photos, the blueprint and pacing, and the title spread. */
export function AutoBuildForm() {
  const form = useAutoBuild((s) => s.form);
  const blueprints = useAutoBuild((s) => s.blueprints);
  const firstDay = useAutoBuild((s) => s.preview?.firstDay ?? null);
  const change = useAutoBuild((s) => s.change);
  const fallback = useAutoBuild((s) => s.fallback);
  const blueprint = blueprints.find((b) => b.id === form.blueprint) ?? null;

  return (
    <div className="flex flex-col">
      <Section title="Photos">
        <Choice
          label="From"
          value={form.photos}
          options={PHOTOS}
          onChange={(photos) => change({ photos })}
        />
        <Choice
          label="Stars"
          value={form.minStars}
          options={STARS}
          onChange={(minStars) => change({ minStars })}
        />
      </Section>

      <Section title="Layout">
        <Field label="Blueprint">
          <select
            aria-label="Blueprint"
            value={form.blueprint ?? ""}
            onChange={(e) => change({ blueprint: e.target.value || null, fields: {} })}
            className={input}
          >
            <option value="">None: chapters from time gaps</option>
            {blueprints.map((b) => (
              <option key={b.id} value={b.id}>
                {b.name}
              </option>
            ))}
          </select>
        </Field>
        <Choice
          label="Designs"
          value={form.designs}
          options={DESIGNS}
          onChange={(designs) => change({ designs })}
        />
        {form.designs !== "simple" && (
          <label className="flex items-center gap-2 py-1.5 pl-[7.75rem] text-mist text-sm">
            <input
              type="checkbox"
              checked={form.words}
              onChange={(e) => change({ words: e.target.checked })}
              className="size-4 accent-gold"
            />
            Designs with words to fill in
          </label>
        )}
        <Choice
          label="Pacing"
          value={form.pacing}
          options={PACING}
          onChange={(pacing) => change({ pacing })}
        />
        <Field label="Spreads">
          <div className="flex items-center gap-3">
            <input
              aria-label="Spreads"
              type="number"
              min={1}
              max={MAX_BUILD_SPREADS}
              value={form.spreads === null || Number.isNaN(form.spreads) ? "" : form.spreads}
              onChange={(e) =>
                change({ spreads: e.target.value === "" ? null : e.target.valueAsNumber })
              }
              placeholder="Auto"
              className="w-20 rounded-lg border border-line bg-canvas/60 px-3 py-1.5 text-ink text-sm tabular-nums placeholder:text-dim"
            />
            <span className="text-dim text-xs">Empty follows the pacing.</span>
          </div>
        </Field>
      </Section>

      <Section title="Title spread">
        <label className="flex items-center gap-2 py-1.5 text-mist text-sm">
          <input
            type="checkbox"
            checked={form.titleSpread}
            onChange={(e) => change({ titleSpread: e.target.checked })}
            className="size-4 accent-gold"
          />
          Open the album with a title spread
        </label>
        {form.titleSpread && (
          <>
            {titleFields(blueprint).map((f) => (
              <Field key={f.key} label={f.label}>
                <input
                  aria-label={f.label}
                  value={form.fields[f.key] ?? ""}
                  onChange={(e) => change({ fields: { ...form.fields, [f.key]: e.target.value } })}
                  maxLength={60}
                  className={input}
                />
              </Field>
            ))}
            {fallback && fillTitle(blueprint?.title ?? "{title}", form.fields) === null && (
              <p className="pb-1.5 pl-[8.75rem] text-dim text-xs">
                Until every name is filled in, the title reads “{fallback}”.
              </p>
            )}
            <Field label="Under it">
              <input
                aria-label="Under it"
                value={form.subtitle ?? firstDay ?? ""}
                onChange={(e) => change({ subtitle: e.target.value })}
                maxLength={80}
                placeholder="A date or a place"
                className={input}
              />
            </Field>
          </>
        )}
      </Section>
    </div>
  );
}
