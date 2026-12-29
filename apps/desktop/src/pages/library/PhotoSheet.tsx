import { useState } from "react";
import { Choice } from "../../components/Choice";
import { Dialog } from "../../components/Dialog";
import { JobProgress } from "../../components/JobProgress";
import { SheetChoices } from "../../components/SheetChoices";
import { selectedInOrder } from "../../lib/selection";
import { useContactSheet } from "../../store/contactSheet";
import { useJobs } from "../../store/jobs";
import { usePhotos } from "../../store/photos";
import { useUi } from "../../store/ui";

/** Photos on printable pages under their file names, for a client to choose from. */
export function PhotoSheetDialog() {
  const open = useUi((s) => s.libraryDialog === "contact");
  return (
    <Dialog
      open={open}
      onClose={() => useUi.getState().setLibraryDialog(null)}
      title="Contact sheet of photos"
      width="w-[min(34rem,94vw)]"
    >
      <PhotoSheet />
    </Dialog>
  );
}

function PhotoSheet() {
  const listed = usePhotos((s) => s.list?.ids) ?? [];
  const selection = usePhotos((s) => s.selection);
  const started = useContactSheet((s) => s.photosJob);
  const error = useContactSheet((s) => s.photosError);
  const make = useContactSheet((s) => s.makeOfPhotos);
  const show = useContactSheet((s) => s.show);
  const running = useJobs((s) =>
    s.jobs.some((j) => j.kind === "contact_sheet" && j.state === "running"),
  );
  const job = useJobs((s) => (started === null ? undefined : s.jobs.find((j) => j.id === started)));
  const selected = selectedInOrder(selection, listed);
  // One photo is what the keyboard is on, not a choice of photos.
  const [which, setWhich] = useState<"selected" | "listed">(
    selected.length > 1 ? "selected" : "listed",
  );
  const [showError, setShowError] = useState<string | null>(null);
  const ids = which === "selected" && selected.length > 0 ? selected : listed;
  const problem = error ?? showError;

  // The dialog is as light as a chosen option, so the choices get a darker track.
  return (
    <div className="px-5 py-5 [&_fieldset]:bg-canvas">
      <p className="mb-3 text-dim text-sm leading-relaxed">
        One PDF to print or send, in the order the Library shows. Each photo has its file name, so
        the names a client sends back go straight into Client picks.
      </p>
      <Choice
        label="Photos"
        value={ids === selected ? "selected" : "listed"}
        options={[
          ...(selected.length > 0
            ? [{ value: "selected" as const, label: `Selected ${selected.length}` }]
            : []),
          { value: "listed" as const, label: `All ${listed.length} listed` },
        ]}
        onChange={setWhich}
      />
      <SheetChoices />
      {job && (
        <JobProgress
          job={job}
          label="Contact sheet progress"
          showLabel="Show file"
          onShow={() => void show().then(setShowError)}
        />
      )}
      {problem && (
        <p role="alert" className="mt-3 text-ember text-sm">
          {problem}
        </p>
      )}
      <div className="mt-5 flex justify-end">
        <button
          type="button"
          data-autofocus
          onClick={() => {
            setShowError(null);
            void make(ids);
          }}
          disabled={running || ids.length === 0}
          title={running ? "A contact sheet is being made." : undefined}
          className="rounded-lg bg-gold px-3.5 py-1.5 font-medium text-canvas text-sm hover:bg-sunbeam disabled:opacity-45"
        >
          Make contact sheet
        </button>
      </div>
    </div>
  );
}
