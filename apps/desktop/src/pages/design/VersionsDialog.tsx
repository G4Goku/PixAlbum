import { type FormEvent, useEffect, useState } from "react";
import { Dialog } from "../../components/Dialog";
import { spreadsText } from "../../lib/album";
import { formatOpened } from "../../lib/time";
import { useAlbum } from "../../store/album";

/** Saved versions of the open album: name the current state, or go back to an earlier one. */
export function VersionsDialog() {
  const open = useAlbum((s) => s.dialog === "versions");
  const versions = useAlbum((s) => s.versions);
  const setDialog = useAlbum((s) => s.setDialog);
  const saveVersion = useAlbum((s) => s.saveVersion);
  const restoreVersion = useAlbum((s) => s.restoreVersion);
  const [label, setLabel] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!open) return;
    setLabel("");
    setError(null);
    void useAlbum.getState().loadVersions();
  }, [open]);

  const save = async (e: FormEvent) => {
    e.preventDefault();
    if (!label.trim() || busy) return;
    setBusy(true);
    const problem = await saveVersion(label);
    setBusy(false);
    setError(problem);
    if (!problem) setLabel("");
  };

  return (
    <Dialog
      open={open}
      onClose={() => setDialog(null)}
      title="Versions"
      width="w-[min(38rem,92vw)]"
    >
      <form onSubmit={(e) => void save(e)} className="flex gap-2 px-5 pt-5">
        <label className="flex-1">
          <span className="sr-only">Version name</span>
          <input
            data-autofocus=""
            value={label}
            onChange={(e) => setLabel(e.target.value)}
            maxLength={80}
            placeholder="Sent to the couple for review"
            className="w-full rounded-lg border border-line bg-canvas/60 px-3 py-2 text-ink text-sm placeholder:text-dim/70"
          />
        </label>
        <button
          type="submit"
          disabled={!label.trim() || busy}
          className="rounded-lg bg-gold px-4 py-2 font-medium text-canvas text-sm hover:bg-sunbeam disabled:cursor-not-allowed disabled:opacity-45"
        >
          Save version
        </button>
      </form>
      {error && (
        <p role="alert" className="px-5 pt-2 text-ember text-sm">
          {error}
        </p>
      )}

      <div className="mt-4 max-h-[min(24rem,50vh)] overflow-auto border-line border-t">
        {versions?.length === 0 && <p className="px-5 py-6 text-dim text-sm">No versions yet.</p>}
        <ul className="divide-y divide-line/60">
          {versions?.map((v) => (
            <li key={v.file} className="flex items-center gap-4 px-5 py-3">
              <div className="min-w-0 flex-1">
                <p className="truncate text-ink text-sm">{v.label}</p>
                <p className="mt-0.5 text-dim text-xs">
                  <span title={v.createdMs === null ? "" : new Date(v.createdMs).toLocaleString()}>
                    {formatOpened(v.createdMs)}
                  </span>
                  <span className="ml-3">{spreadsText(v.spreads)}</span>
                  {v.auto && <span className="ml-3">Saved automatically</span>}
                </p>
              </div>
              <button
                type="button"
                onClick={() => void restoreVersion(v.file)}
                className="shrink-0 rounded-lg border border-line px-3 py-1.5 text-mist text-sm hover:bg-line/50 hover:text-ink"
              >
                Restore
              </button>
            </li>
          ))}
        </ul>
      </div>
      <p className="border-line border-t px-5 py-3 text-dim text-xs leading-relaxed">
        PixAlbum keeps a version from the first time you open an album each day. Restore is one
        step: Undo takes it back.
      </p>
    </Dialog>
  );
}
