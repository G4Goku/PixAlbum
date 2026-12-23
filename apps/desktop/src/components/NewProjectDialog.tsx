import { type FormEvent, useEffect, useRef, useState } from "react";
import { cloudSyncWarning } from "../lib/location";
import { defaultProjectParent, pickFolder, useProject } from "../store/project";

/** Name the event and choose where its `.pxa` project folder goes. */
export function NewProjectDialog() {
  const open = useProject((s) => s.newDialogOpen);
  const setOpen = useProject((s) => s.setNewDialogOpen);
  const create = useProject((s) => s.create);
  const busy = useProject((s) => s.busy);
  const ref = useRef<HTMLDialogElement>(null);
  const [name, setName] = useState("");
  const [parent, setParent] = useState("");
  const [error, setError] = useState<string | null>(null);
  const syncWarning = cloudSyncWarning(parent);

  useEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    if (open && !dialog.open) {
      setName("");
      setError(null);
      defaultProjectParent()
        .then(setParent)
        .catch(() => setParent(""));
      dialog.showModal();
    }
    if (!open && dialog.open) dialog.close();
  }, [open]);

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    if (!name.trim() || !parent) return;
    setError(await create(parent, name.trim()));
  };

  const changeFolder = async () => {
    const folder = await pickFolder(parent);
    if (folder) setParent(folder);
  };

  return (
    <dialog
      ref={ref}
      onClose={() => setOpen(false)}
      aria-labelledby="new-project-title"
      className="m-auto w-[min(32rem,92vw)] rounded-xl border border-line bg-raised p-0 text-ink shadow-[0_24px_64px_rgba(0,0,0,0.55)] backdrop:bg-black/55"
    >
      <form onSubmit={(e) => void submit(e)}>
        <h2
          id="new-project-title"
          className="border-line border-b px-5 py-4 font-semibold text-base"
        >
          New project
        </h2>

        <div className="flex flex-col gap-5 px-5 py-5">
          <label className="block">
            <span className="font-medium text-sm">Event name</span>
            <input
              value={name}
              onChange={(e) => setName(e.target.value)}
              maxLength={80}
              placeholder="Meera & Arjun wedding"
              spellCheck={false}
              className="mt-1.5 w-full rounded-lg border border-line bg-canvas/60 px-3 py-2 text-ink text-sm outline-offset-0 placeholder:text-dim/70"
            />
          </label>

          <div>
            <span className="font-medium text-sm">Location</span>
            <div className="mt-1.5 flex items-center gap-2">
              <span
                title={parent}
                className="min-w-0 flex-1 truncate rounded-lg border border-line bg-canvas/60 px-3 py-2 text-mist text-sm"
              >
                {parent || "Choose a folder"}
              </span>
              <button
                type="button"
                onClick={() => void changeFolder()}
                className="shrink-0 rounded-lg border border-line px-3.5 py-2 text-mist text-sm hover:bg-line/50 hover:text-ink"
              >
                Change
              </button>
            </div>
            <p className="mt-1.5 text-dim text-xs">
              The project is saved here as a .pxa folder. Your photos stay where they are.
            </p>
            {syncWarning && <p className="mt-1.5 text-ember text-xs">{syncWarning}</p>}
          </div>

          {error && (
            <p role="alert" className="text-ember text-sm">
              {error}
            </p>
          )}
        </div>

        <footer className="flex justify-end gap-2 border-line border-t px-5 py-3.5">
          <button
            type="button"
            onClick={() => setOpen(false)}
            className="rounded-lg px-3.5 py-2 text-mist text-sm hover:bg-line/50 hover:text-ink"
          >
            Cancel
          </button>
          <button
            type="submit"
            disabled={busy || !name.trim() || !parent}
            className="rounded-lg bg-gold px-4 py-2 font-medium text-canvas text-sm hover:bg-sunbeam disabled:cursor-not-allowed disabled:opacity-45"
          >
            Create project
          </button>
        </footer>
      </form>
    </dialog>
  );
}
