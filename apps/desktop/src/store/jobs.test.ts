import type { JobProgress } from "@pixalbum/bindings";
import { beforeEach, describe, expect, it } from "vitest";
import { useJobs, waitForJob } from "./jobs";

const job = (id: number, state: JobProgress["state"], message = ""): JobProgress => ({
  id,
  kind: "import",
  state,
  done: 0,
  total: 40,
  message,
});

describe("waitForJob", () => {
  beforeEach(() => useJobs.setState({ jobs: [] }));

  it("resolves once the job ends, not on other jobs", async () => {
    let ended: JobProgress | null = null;
    const waiting = waitForJob(7).then((j) => {
      ended = j;
    });
    useJobs.getState().upsert(job(7, "running"));
    useJobs.getState().upsert(job(8, "done"));
    await Promise.resolve();
    expect(ended).toBeNull();
    useJobs.getState().upsert(job(7, "done", "40 added"));
    await waiting;
    expect(ended).toMatchObject({ id: 7, state: "done", message: "40 added" });
  });

  it("resolves at once for a job that already failed", async () => {
    useJobs.getState().upsert(job(3, "failed", "Import failed: disk full"));
    await expect(waitForJob(3)).resolves.toMatchObject({ state: "failed" });
  });
});
