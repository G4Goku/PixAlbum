import type { JobProgress, ProjectInfo } from "@pixalbum/bindings";

/**
 * The open project with a new photo count, when `path` is that project. A late event from a
 * project that was closed or replaced changes nothing.
 */
export function withPhotoCount(
  current: ProjectInfo | null,
  path: string,
  photoCount: number,
): ProjectInfo | null {
  if (!current || current.path !== path || current.photoCount === photoCount) return current;
  return { ...current, photoCount };
}

/** True while an import job runs. Only one can run at a time. */
export function importRunning(jobs: readonly JobProgress[]): boolean {
  return jobs.some((j) => j.kind === "import" && j.state === "running");
}
