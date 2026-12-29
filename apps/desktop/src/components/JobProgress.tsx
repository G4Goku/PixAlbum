import type { JobProgress as Job } from "@pixalbum/bindings";
import { useJobs } from "../store/jobs";

/**
 * A job started from a panel: a bar with Stop while it runs, then how it ended, with a button
 * to show what it made.
 */
export function JobProgress({
  job,
  label,
  showLabel,
  onShow,
}: {
  job: Job;
  /** The progress bar's name, for screen readers. */
  label: string;
  showLabel: string;
  onShow: () => void;
}) {
  const cancel = useJobs((s) => s.cancel);
  if (job.state === "running") {
    return (
      <div aria-live="polite" className="mt-4">
        <div className="flex items-baseline justify-between gap-4">
          <p className="text-sm">
            Drawing {Math.min(job.done + 1, job.total)} of {job.total}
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
          aria-label={label}
          aria-valuemin={0}
          aria-valuemax={job.total}
          aria-valuenow={job.done}
          className="mt-3 h-1 overflow-hidden rounded-full bg-raised"
        >
          <div
            className="h-full bg-gold transition-[width]"
            style={{ width: `${job.total ? (job.done / job.total) * 100 : 0}%` }}
          />
        </div>
      </div>
    );
  }
  return (
    <div
      aria-live="polite"
      className="mt-4 flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-line border-t pt-3"
    >
      <p className={`text-sm ${job.state === "failed" ? "text-ember" : "text-mist"}`}>
        {job.message}
      </p>
      {job.state === "done" && (
        <button
          type="button"
          onClick={onShow}
          className="rounded-lg border border-line px-3 py-1.5 text-ink text-sm hover:border-mist/45"
        >
          {showLabel}
        </button>
      )}
    </div>
  );
}
