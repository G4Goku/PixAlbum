import { type FormEvent, useEffect, useState } from "react";
import { Dialog } from "../../components/Dialog";
import {
  canContinue,
  type Draft,
  EMPTY_DRAFT,
  nextStep,
  prevStep,
  STEP_TITLES,
  toSpec,
  WIZARD_STEPS,
  type WizardStep,
} from "../../lib/albumWizard";
import { useAlbum } from "../../store/album";
import { useAutoBuild } from "../../store/autoBuild";
import { WizardEvent } from "./WizardEvent";
import { WizardSize } from "./WizardSize";
import { WizardStart } from "./WizardStart";
import { WizardStyle } from "./WizardStyle";

const STEP_NAMES: Record<WizardStep, string> = {
  event: "Event",
  size: "Size",
  style: "Style",
  start: "Start",
};

/** New album: the event, the print size, a style and the name, then empty spreads or Auto Build. */
export function NewAlbumWizard() {
  const open = useAlbum((s) => s.dialog === "wizard");
  const setDialog = useAlbum((s) => s.setDialog);
  return (
    <Dialog
      open={open}
      onClose={() => setDialog(null)}
      title="New album"
      width="w-[min(48rem,94vw)]"
    >
      <WizardBody />
    </Dialog>
  );
}

/** Mounted each time the dialog opens, so every album starts from a blank draft. */
function WizardBody() {
  const setDialog = useAlbum((s) => s.setDialog);
  const catalog = useAlbum((s) => s.catalog);
  const [step, setStep] = useState<WizardStep>("event");
  const [draft, setDraft] = useState<Draft>(EMPTY_DRAFT);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const a = useAlbum.getState();
    void a.loadCatalog();
    void a.loadPresets();
  }, []);

  const change = (patch: Partial<Draft>) => setDraft((d) => ({ ...d, ...patch }));
  const events = catalog?.events ?? [];
  const next = nextStep(step);
  const back = prevStep(step);
  const building = step === "start" && draft.start === "build";
  const built = useAutoBuild((s) => s.preview !== null && s.problem === null);
  const ready = canContinue(step, draft) && (!building || built);
  const spec = toSpec(draft, events);

  const advance = async (e?: FormEvent) => {
    e?.preventDefault();
    if (!ready || busy) return;
    if (next) {
      setStep(next);
      return;
    }
    if (!spec) return;
    setBusy(true);
    const problem = await useAlbum.getState().create(spec);
    setBusy(false);
    setError(problem);
    // The new album is open (and the wizard closed): lay it out as one step to undo.
    if (!problem && building) await useAutoBuild.getState().build();
  };

  return (
    <form onSubmit={(e) => void advance(e)}>
      <div className="flex items-baseline justify-between gap-4 px-5 pt-4">
        <h3 className="font-medium text-[1.0625rem]">{STEP_TITLES[step]}</h3>
        <ol className="flex gap-4 text-xs" aria-label="Steps">
          {WIZARD_STEPS.map((s, i) => (
            <li
              key={s}
              aria-current={s === step ? "step" : undefined}
              className={s === step ? "text-ink" : "text-dim"}
            >
              {i + 1} {STEP_NAMES[s]}
            </li>
          ))}
        </ol>
      </div>

      {/* Keyed by step, so each step starts scrolled to the top. */}
      <div key={step} className="h-[min(27rem,58vh)] overflow-auto px-5 pt-3 pb-4">
        {step === "event" && (
          <WizardEvent
            events={events}
            selected={draft.event}
            onPick={(event) => change({ event })}
            onChoose={(event) => {
              change({ event });
              setStep("size");
            }}
          />
        )}
        {step === "size" && <WizardSize draft={draft} onChange={change} />}
        {step === "start" && <WizardStart draft={draft} spec={spec} onChange={change} />}
        {step === "style" && (
          <WizardStyle
            styles={catalog?.styles ?? []}
            events={events}
            draft={draft}
            onChange={change}
          />
        )}
      </div>

      {error && (
        <p role="alert" className="px-5 pb-3 text-ember text-sm">
          {error}
        </p>
      )}
      <footer className="flex items-center justify-between gap-2 border-line border-t px-5 py-3.5">
        <button
          type="button"
          onClick={() => back && setStep(back)}
          className={`rounded-lg px-3.5 py-2 text-mist text-sm hover:bg-line/50 hover:text-ink ${back ? "" : "invisible"}`}
        >
          Back
        </button>
        <div className="flex gap-2">
          <button
            type="button"
            onClick={() => setDialog(null)}
            className="rounded-lg px-3.5 py-2 text-mist text-sm hover:bg-line/50 hover:text-ink"
          >
            Cancel
          </button>
          <button
            type="submit"
            disabled={!ready || busy}
            className="rounded-lg bg-gold px-4 py-2 font-medium text-canvas text-sm hover:bg-sunbeam disabled:cursor-not-allowed disabled:opacity-45"
          >
            {next ? "Continue" : building ? "Create and build" : "Create album"}
          </button>
        </div>
      </footer>
    </form>
  );
}
