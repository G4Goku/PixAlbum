import { type ClientFileView, commands } from "@pixalbum/bindings";
import { useEffect, useState } from "react";
import { errorMessage, inApp } from "../../lib/app";
import { fileLine } from "../../lib/comments";
import { useComments } from "../../store/comments";

/**
 * Below the proofs: import the comments file a client saved, and the files imported so far.
 * The comments themselves are in the editor's Comments panel, on their spreads.
 */
export function ProofComments({ albumId }: { albumId: string }) {
  const [files, setFiles] = useState<ClientFileView[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const busy = useComments((s) => s.busy);
  const note = useComments((s) => s.note);
  const importError = useComments((s) => s.error);
  const importFile = useComments((s) => s.importFile);

  // biome-ignore lint/correctness/useExhaustiveDependencies: each import (Claude Code's too) sets `note`; the list reloads then.
  useEffect(() => {
    if (!inApp) return;
    let live = true;
    commands
      .proofComments(albumId)
      .then((got) => live && setFiles(got.files))
      .catch((err: unknown) => live && setError(errorMessage(err)));
    return () => {
      live = false;
    };
  }, [albumId, note]);

  const approved = files?.find((f) => f.albumApproved);
  return (
    <div className="mt-4 border-line border-t pt-3">
      <div className="flex items-baseline justify-between gap-4">
        <p className="text-sm">Client comments</p>
        <button
          type="button"
          onClick={() => void importFile(albumId)}
          disabled={busy}
          className="rounded-lg border border-line px-3 py-1.5 text-ink text-sm hover:border-mist/45 disabled:opacity-40"
        >
          Import comments…
        </button>
      </div>
      {files && files.length === 0 && (
        <p className="mt-1 text-dim text-xs">
          Import the file a client saved from a proof to see their comments on the spreads.
        </p>
      )}
      {files && files.length > 0 && (
        <ul className="mt-2 flex flex-col gap-1">
          {files.map((f) => (
            <li key={`${f.round}/${f.client}`} className="text-mist text-xs">
              {fileLine(f)}
            </li>
          ))}
        </ul>
      )}
      {approved && (
        <p className="mt-2 text-gold text-xs">
          {approved.client} approved the album on proof {approved.round}.
        </p>
      )}
      {note && <p className="mt-2 text-dim text-xs">{note}</p>}
      {(error ?? importError) && (
        <p role="alert" className="mt-2 text-ember text-xs">
          {error ?? importError}
        </p>
      )}
    </div>
  );
}
