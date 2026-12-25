import { commands, events, type JobProgress } from "@pixalbum/bindings";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { upsertJob } from "../lib/jobs";

interface JobsState {
  /** Running jobs and recently ended ones, oldest first. */
  jobs: JobProgress[];
  upsert: (job: JobProgress) => void;
  /** Returns an error message, or null. */
  cancel: (id: number) => Promise<string | null>;
  /** Forgets ended jobs, e.g. when another project opens: their summaries belong to the old one. */
  clearEnded: () => void;
}

export const useJobs = create<JobsState>()((set) => ({
  jobs: [],
  upsert: (job) => set((s) => ({ jobs: upsertJob(s.jobs, job) })),
  clearEnded: () => set((s) => ({ jobs: s.jobs.filter((j) => j.state === "running") })),
  cancel: async (id) => {
    if (!inApp) return null;
    try {
      await commands.jobCancel(id);
      return null;
    } catch (err) {
      return errorMessage(err);
    }
  },
}));

/** Resolves with job `id` once it has ended (done, failed or cancelled). */
export function waitForJob(id: number): Promise<JobProgress> {
  return new Promise((resolve) => {
    const ended = (jobs: JobProgress[]) =>
      jobs.find((j) => j.id === id && j.state !== "running") ?? null;
    const now = ended(useJobs.getState().jobs);
    if (now) {
      resolve(now);
      return;
    }
    const stop = useJobs.subscribe((s) => {
      const job = ended(s.jobs);
      if (job) {
        stop();
        resolve(job);
      }
    });
  });
}

/** Follows job progress events and loads the jobs already running. Returns the unsubscribe. */
export async function followJobs(): Promise<() => void> {
  if (!inApp) return () => {};
  // Subscribe first so no report is lost between the list call and the subscription.
  const unlisten = await events.jobProgressEvent.listen((e) =>
    useJobs.getState().upsert(e.payload),
  );
  const running = await commands.jobsList();
  useJobs.setState((s) => ({ jobs: running.reduce(upsertJob, s.jobs) }));
  return unlisten;
}
