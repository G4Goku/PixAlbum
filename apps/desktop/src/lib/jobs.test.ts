import type { JobProgress } from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import { currentJob, jobLine, lastImport, upsertJob } from "./jobs";

const job = (id: number, state: JobProgress["state"], done = 0, total = 0): JobProgress => ({
  id,
  kind: "import",
  state,
  done,
  total,
  message: state === "running" ? "Reading photos" : "2,031 added",
});

describe("jobs", () => {
  it("updates in place and never reopens an ended job", () => {
    let list = upsertJob([], job(1, "running", 5, 10));
    list = upsertJob(list, job(2, "running"));
    list = upsertJob(list, job(1, "done", 10, 10));
    expect(list.map((j) => [j.id, j.state])).toEqual([
      [1, "done"],
      [2, "running"],
    ]);
    expect(upsertJob(list, job(1, "running", 7, 10))).toBe(list);
  });

  it("shows the newest running job, else the newest ended one", () => {
    expect(currentJob([])).toBeNull();
    expect(currentJob([job(1, "running"), job(2, "done")])?.id).toBe(1);
    expect(currentJob([job(1, "done"), job(2, "failed")])?.id).toBe(2);
  });

  it("keeps a running import in view while previews run, and remembers its summary", () => {
    const previews: JobProgress = { ...job(2, "running"), kind: "previews" };
    expect(currentJob([job(1, "running"), previews])?.id).toBe(1);
    expect(currentJob([job(1, "done"), previews])?.id).toBe(2);
    expect(lastImport([job(1, "done"), previews])?.message).toBe("2,031 added");
    expect(lastImport([job(1, "running")])).toBeNull();
  });

  it("describes progress with counts, and ended jobs by their summary", () => {
    expect(jobLine(job(1, "running", 1200, 2000), "en")).toBe("Reading photos 1,200 of 2,000");
    expect(jobLine(job(1, "running"), "en")).toBe("Reading photos");
    expect(jobLine(job(1, "done", 2031, 2031), "en")).toBe("2,031 added");
  });
});
