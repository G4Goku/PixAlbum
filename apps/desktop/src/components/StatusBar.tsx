import type { AppInfo, ProjectInfo } from "@pixalbum/bindings";
import { currentJob, jobLine } from "../lib/jobs";
import { useJobs } from "../store/jobs";
import { useShare } from "../store/share";
import { useUi } from "../store/ui";

const OS_NAMES: Record<string, string> = { windows: "Windows", macos: "macOS", linux: "Linux" };
const ARCH_NAMES: Record<string, string> = { x86_64: "x64", aarch64: "Arm64" };

/** The current background job: progress with a Cancel button, or the summary once it ended. */
function JobStatus() {
  const job = useJobs((s) => currentJob(s.jobs));
  const cancel = useJobs((s) => s.cancel);
  if (!job) return null;

  const running = job.state === "running";
  return (
    <span className="flex min-w-0 items-center gap-2">
      <span className={`truncate ${job.state === "failed" ? "text-ember" : "text-mist"}`}>
        {jobLine(job)}
      </span>
      {running && (
        <button
          type="button"
          onClick={() => void cancel(job.id)}
          className="shrink-0 rounded px-1.5 text-dim hover:bg-line/60 hover:text-ink"
        >
          Cancel
        </button>
      )}
    </span>
  );
}

/** While a proof is shared on the network: which, and a way to its card on the Export page. */
function ShareStatus() {
  const view = useShare((s) => s.view);
  const goTo = useUi((s) => s.goTo);
  if (!view) return null;
  return (
    <button
      type="button"
      onClick={() => goTo("export")}
      title={view.url}
      className="flex shrink-0 items-center gap-1.5 rounded px-1.5 text-mist hover:bg-line/60 hover:text-ink"
    >
      <span aria-hidden="true" className="size-1.5 rounded-full bg-gold" />
      Sharing proof {view.round}
    </button>
  );
}

export function StatusBar({
  info,
  project,
  notice,
}: {
  info: AppInfo | null;
  project: ProjectInfo | null;
  notice: string | null;
}) {
  return (
    <footer className="col-span-2 flex h-7 items-center justify-between gap-6 border-line/70 border-t bg-panel px-4 text-dim text-xs">
      <span className="flex min-w-0 gap-4" role="status">
        {notice ? (
          <span className="truncate text-ember">{notice}</span>
        ) : project ? (
          <>
            <span className="truncate text-mist" title={project.path}>
              {project.name}
            </span>
            <span className="shrink-0">
              {project.photoCount === 1 ? "1 photo" : `${project.photoCount} photos`}
            </span>
          </>
        ) : (
          <span>No project open</span>
        )}
        <ShareStatus />
        <JobStatus />
      </span>
      {info ? (
        <span className="flex shrink-0 gap-4">
          <span>PixAlbum {info.version}</span>
          {info.profile === "debug" && <span>Debug build</span>}
          <span>
            {OS_NAMES[info.os] ?? info.os} {ARCH_NAMES[info.arch] ?? info.arch}
          </span>
        </span>
      ) : (
        <span className="shrink-0">Browser preview</span>
      )}
    </footer>
  );
}
