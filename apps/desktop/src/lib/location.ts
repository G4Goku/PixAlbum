// Same list as `CLOUD_SYNC_MARKERS` in crates/album-catalog/src/project.rs.
const CLOUD_SYNC_MARKERS = ["onedrive", "dropbox", "google drive", "icloud", "box sync"];

/** A warning for the New Project dialog when the folder is synced by a cloud client, else null. */
export function cloudSyncWarning(path: string): string | null {
  const synced = path
    .split(/[\\/]/)
    .some((part) => CLOUD_SYNC_MARKERS.some((m) => part.toLowerCase().startsWith(m)));
  return synced
    ? "This folder is synced to the cloud. Syncing can damage a project while it is open, so a local folder is safer."
    : null;
}
