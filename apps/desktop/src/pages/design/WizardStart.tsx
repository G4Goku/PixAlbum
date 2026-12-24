import type { NewAlbum_Deserialize as NewAlbum } from "@pixalbum/bindings";
import { useEffect } from "react";
import { type Draft, MAX_START_SPREADS, type StartWith } from "../../lib/albumWizard";
import { useAutoBuild } from "../../store/autoBuild";
import { AutoBuildForm } from "./AutoBuildForm";
import { BuildPreview } from "./BuildPreview";

const STARTS: { value: StartWith; name: string; text: string }[] = [
  { value: "empty", name: "Empty spreads", text: "Design every spread by hand." },
  {
    value: "build",
    name: "Auto Build",
    text: "Lay the project's photos out in time order, a chapter for each part of the day.",
  },
];

/** Step 4: start with empty spreads, or Auto Build from the project's photos. */
export function WizardStart({
  draft,
  spec,
  onChange,
}: {
  draft: Draft;
  /** The album the other steps describe. */
  spec: NewAlbum | null;
  onChange: (patch: Partial<Draft>) => void;
}) {
  return (
    <div className="flex flex-col gap-5">
      <div className="grid grid-cols-2 gap-2">
        {STARTS.map((s) => (
          <button
            key={s.value}
            type="button"
            aria-pressed={draft.start === s.value}
            onClick={() => onChange({ start: s.value })}
            className={`flex flex-col rounded-lg border px-3 py-2.5 text-left ${
              draft.start === s.value
                ? "border-gold bg-gold/10"
                : "border-line/70 hover:border-mist/40"
            }`}
          >
            <span className="text-ink text-sm">{s.name}</span>
            <span className="mt-1 text-dim text-xs leading-snug">{s.text}</span>
          </button>
        ))}
      </div>
      {draft.start === "empty" && (
        <label className="flex items-center gap-3 text-sm">
          <span className="font-medium">Spreads to start with</span>
          <input
            type="number"
            min={1}
            max={MAX_START_SPREADS}
            value={Number.isNaN(draft.spreads) ? "" : draft.spreads}
            onChange={(e) => onChange({ spreads: e.target.valueAsNumber })}
            className="w-20 rounded-lg border border-line bg-canvas/60 px-3 py-1.5 text-ink tabular-nums"
          />
          <span className="text-dim text-xs">Add or remove spreads at any time.</span>
        </label>
      )}
      {draft.start === "build" && spec && <WizardBuild spec={spec} />}
    </div>
  );
}

/** The Auto Build form for the draft album, started afresh each time it shows. */
function WizardBuild({ spec }: { spec: NewAlbum }) {
  // biome-ignore lint/correctness/useExhaustiveDependencies: the draft does not change on this step.
  useEffect(() => {
    void useAutoBuild.getState().start({ kind: "draft", spec }, spec.event);
  }, []);
  return (
    <div className="grid grid-cols-[1fr_14rem] gap-6">
      <AutoBuildForm />
      <aside className="border-line/60 border-l pl-5">
        <BuildPreview />
      </aside>
    </div>
  );
}
