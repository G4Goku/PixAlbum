import { BUCKETS } from "../../lib/cull";
import { useCull } from "../../store/cull";
import { useJobs } from "../../store/jobs";

/** The buckets, with how many photos each holds, and the checks' progress while they run. */
export function CullRail() {
  const bucket = useCull((s) => s.bucket);
  const counts = useCull((s) => s.counts);
  const checking = useJobs((s) =>
    s.jobs.find((j) => j.kind === "analysis" && j.state === "running"),
  );

  return (
    <nav
      aria-label="Cull buckets"
      className="w-56 shrink-0 overflow-y-auto border-line border-r py-3"
    >
      <ul className="space-y-0.5 px-2">
        {BUCKETS.map((b, i) => {
          const count = counts?.[i];
          const current = b.id === bucket;
          return (
            <li key={b.id}>
              <button
                type="button"
                aria-current={current ? "page" : undefined}
                onClick={() => useCull.getState().open(b.id)}
                className={`flex w-full items-baseline justify-between gap-2 rounded-md py-1.5 pr-2.5 text-left text-sm ${
                  b.indent ? "pl-6" : "pl-2.5"
                } ${current ? "bg-raised text-ink" : "text-mist hover:bg-raised/60 hover:text-ink"}`}
              >
                <span className="truncate">{b.label}</span>
                <span
                  className={`shrink-0 text-xs tabular-nums ${
                    b.action && count ? "text-sunbeam" : "text-dim"
                  }`}
                >
                  {count === undefined ? "" : count.toLocaleString("en-US")}
                </span>
              </button>
            </li>
          );
        })}
      </ul>
      <p className="mt-4 px-4.5 text-dim text-xs leading-relaxed" aria-live="polite">
        {checking
          ? `Checking photos… ${checking.done.toLocaleString("en-US")} of ${checking.total.toLocaleString("en-US")}`
          : "Suggestions only: nothing is marked until you say so. Ctrl+Z undoes a batch."}
      </p>
    </nav>
  );
}
