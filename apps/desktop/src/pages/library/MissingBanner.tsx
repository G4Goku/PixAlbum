import { FolderSearch } from "lucide-react";
import { useFiles } from "../../store/files";
import { useJobs } from "../../store/jobs";
import { usePhotos } from "../../store/photos";

/** Says when photo files cannot be found, and offers to look for them. */
export function MissingBanner() {
  const missing = useFiles((s) => s.missing);
  const error = useFiles((s) => s.error);
  const searching = useJobs((s) =>
    s.jobs.some((j) => j.kind === "relink" && j.state === "running"),
  );
  if (missing === 0 && !error) return null;

  const photos = missing === 1 ? "1 photo can't be found" : `${missing} photos can't be found`;
  return (
    <div
      role="status"
      className="mx-8 mt-2 flex items-center gap-3 rounded-lg border border-ember/40 bg-ember/10 px-3 py-2 text-sm"
    >
      <FolderSearch className="size-4 shrink-0 text-ember" aria-hidden="true" />
      <p className="min-w-0 flex-1 text-mist">
        {error ??
          `${photos}. Their folder may have moved or been renamed, or a drive is unplugged. Marks and previews are kept.`}
      </p>
      {missing > 0 && (
        <>
          <button
            type="button"
            onClick={() => usePhotos.getState().setTyped("missing")}
            className="shrink-0 rounded-md px-2.5 py-1 text-mist hover:bg-line/60 hover:text-ink"
          >
            Show them
          </button>
          <button
            type="button"
            onClick={() => void useFiles.getState().relink()}
            disabled={searching}
            className="shrink-0 rounded-md border border-line px-2.5 py-1 text-ink hover:bg-raised disabled:opacity-45"
          >
            {searching ? "Looking…" : "Find them…"}
          </button>
        </>
      )}
    </div>
  );
}
