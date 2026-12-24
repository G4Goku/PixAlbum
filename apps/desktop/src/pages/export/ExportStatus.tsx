import { useExport } from "../../store/exportPage";
import { useJobs } from "../../store/jobs";

/** The export started from this page: progress with Stop, then where the files are. */
export function ExportStatus() {
  const started = useExport((s) => s.started);
  const showFiles = useExport((s) => s.showFiles);
  const job = useJobs((s) => (started ? s.jobs.find((j) => j.id === started.job) : undefined));
  const cancel = useJobs((s) => s.cancel);
  if (!started || !job) return null;
  const n = new Intl.NumberFormat();
  const share = job.total > 0 ? job.done / job.total : 0;

  return (
    <section
      aria-label="Export"
      aria-live="polite"
      className="rounded-xl border border-line bg-panel p-4"
    >
      {job.state === "running" ? (
        <>
          <div className="flex items-baseline justify-between gap-4">
            <p className="text-sm">
              Exporting spread {n.format(Math.min(job.done + 1, job.total))} of{" "}
              {n.format(job.total)}
            </p>
            <button
              type="button"
              onClick={() => void cancel(job.id)}
              className="text-mist text-sm hover:text-ink"
            >
              Stop
            </button>
          </div>
          <div
            role="progressbar"
            aria-label="Export progress"
            aria-valuemin={0}
            aria-valuemax={job.total}
            aria-valuenow={job.done}
            className="mt-3 h-1 overflow-hidden rounded-full bg-raised"
          >
            <div
              className="h-full bg-gold transition-[width]"
              style={{ width: `${share * 100}%` }}
            />
          </div>
          <p className="mt-2 text-dim text-xs">
            Finished spreads are kept if you stop; exporting again picks up from there.
          </p>
        </>
      ) : (
        <>
          <p className={`text-sm ${job.state === "failed" ? "text-ember" : "text-ink"}`}>
            {job.message}
          </p>
          <p className="mt-1 break-all text-dim text-xs">{started.folder}</p>
          {job.state === "done" && (
            <>
              <button
                type="button"
                onClick={() => void showFiles()}
                className="mt-3 rounded-lg border border-line px-3 py-1.5 text-ink text-sm hover:border-mist/45"
              >
                Show files
              </button>
              <p className="mt-2 text-dim text-xs">
                export-report.txt in the folder lists every file with its size, checksum and the PPI
                of each photo.
              </p>
            </>
          )}
        </>
      )}
    </section>
  );
}
