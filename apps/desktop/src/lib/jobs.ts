import type { JobProgress } from "@pixalbum/bindings";

/**
 * Adds or updates a job, keeping list order. A late "running" report never overwrites a job
 * that has already ended (the list call and the event stream can cross).
 */
export function upsertJob(jobs: JobProgress[], job: JobProgress): JobProgress[] {
  const i = jobs.findIndex((j) => j.id === job.id);
  if (i === -1) return [...jobs, job];
  const old = jobs[i] as JobProgress;
  if (old.state !== "running" && job.state === "running") return jobs;
  return jobs.map((j, k) => (k === i ? job : j));
}

/**
 * The job the status bar shows: a running import (the user started it and may want to cancel
 * it), else the newest running job, else the newest that ended.
 */
export function currentJob(jobs: JobProgress[]): JobProgress | null {
  const running = jobs.filter((j) => j.state === "running");
  return running.find((j) => j.kind === "import") ?? running.at(-1) ?? jobs.at(-1) ?? null;
}

/** The last import that ended, for its summary ("2,031 added, 12 already in the project"). */
export function lastImport(jobs: JobProgress[]): JobProgress | null {
  for (let i = jobs.length - 1; i >= 0; i--) {
    const job = jobs[i] as JobProgress;
    if (job.kind === "import" && job.state !== "running") return job;
  }
  return null;
}

/** "Reading photos 120 of 2,000", or the summary once the job has ended. */
export function jobLine(job: JobProgress, locale?: string): string {
  if (job.state !== "running" || job.total === 0) return job.message;
  const n = new Intl.NumberFormat(locale);
  return `${job.message} ${n.format(job.done)} of ${n.format(job.total)}`;
}
