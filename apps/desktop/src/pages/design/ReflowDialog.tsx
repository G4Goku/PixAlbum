import { type FormEvent, useId } from "react";
import { Dialog } from "../../components/Dialog";
import { useReflow } from "../../store/reflow";
import { SizePicker } from "./WizardSize";

/** "Copy at another size": the album laid out again as a new album, for parent and mini books. */
export function ReflowDialog() {
  const source = useReflow((s) => s.source);
  const preset = useReflow((s) => s.preset);
  const name = useReflow((s) => s.name);
  const busy = useReflow((s) => s.busy);
  const error = useReflow((s) => s.error);
  const nameId = useId();
  const r = useReflow.getState;

  const submit = (e: FormEvent) => {
    e.preventDefault();
    void r().run();
  };

  return (
    <Dialog
      open={source !== null}
      onClose={() => {
        if (!busy) r().close();
      }}
      title="Copy at another size"
      width="w-[min(46rem,94vw)]"
    >
      <form onSubmit={submit} className="flex max-h-[min(44rem,82vh)] flex-col">
        <div className="min-h-0 flex-1 overflow-auto px-5 py-4">
          <p className="mb-4 max-w-[36rem] text-mist text-sm leading-relaxed">
            The copy is a new album with the same photos, text and backgrounds. Each spread keeps
            its layout where it suits the new size, or takes the best one for its photos.{" "}
            <span className="text-dim">“{source?.name}” stays as it is.</span>
          </p>
          {source && (
            <SizePicker
              selected={preset?.id ?? null}
              onPick={(p) => r().pick(p)}
              current={source.preset}
            />
          )}
          <label htmlFor={nameId} className="mt-5 mb-1.5 block text-dim text-xs">
            Name of the copy
          </label>
          <input
            id={nameId}
            value={name}
            onChange={(e) => r().setName(e.target.value)}
            className="w-full max-w-[28rem] rounded-lg border border-line bg-canvas px-3 py-2 text-ink text-sm"
          />
          {error && (
            <p role="alert" className="mt-3 text-ember text-sm">
              {error}
            </p>
          )}
        </div>
        <footer className="flex items-center justify-end gap-2 border-line border-t px-5 py-3.5">
          <span className="mr-auto text-dim text-xs">
            {preset ? `Copies onto ${preset.name}.` : "Choose the new size."}
          </span>
          <button
            type="button"
            disabled={busy}
            onClick={() => r().close()}
            className="rounded-lg px-3.5 py-2 text-mist text-sm hover:bg-line/50 hover:text-ink"
          >
            Cancel
          </button>
          <button
            type="submit"
            disabled={!preset || busy}
            className="rounded-lg bg-gold px-4 py-2 font-medium text-canvas text-sm hover:bg-sunbeam disabled:cursor-not-allowed disabled:opacity-45"
          >
            {busy ? "Making the copy…" : "Make the copy"}
          </button>
        </footer>
      </form>
    </Dialog>
  );
}
