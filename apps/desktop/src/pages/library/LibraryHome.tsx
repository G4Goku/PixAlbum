import type { PhotoColumns, ProjectInfo } from "@pixalbum/bindings";
import { Clock, FileText, ImagePlus, ListChecks } from "lucide-react";
import { useEffect } from "react";
import { PageHeader } from "../../components/PageHeader";
import { buildFilter, countLine } from "../../lib/filter";
import { importRunning } from "../../lib/library";
import { useFiles } from "../../store/files";
import { useJobs } from "../../store/jobs";
import { useLibrary } from "../../store/library";
import { useMarks } from "../../store/marks";
import { usePhotos } from "../../store/photos";
import { useUi } from "../../store/ui";
import { CameraTimesDialog } from "./CameraTimes";
import { ClientListDialog } from "./ClientList";
import { Compare } from "./Compare";
import { ImportIntro } from "./ImportIntro";
import { LibraryToolbar } from "./LibraryToolbar";
import { Loupe } from "./Loupe";
import { MarkToast } from "./MarkToast";
import { MissingBanner } from "./MissingBanner";
import { PhotoGrid } from "./PhotoGrid";
import { PhotoSheetDialog } from "./PhotoSheet";
import { useLibraryKeys } from "./useLibraryKeys";

/** The Library page with a project open: import, then browse the photos. */
export function LibraryHome({ project }: { project: ProjectInfo }) {
  const list = usePhotos((s) => s.list);
  const filterError = usePhotos((s) => s.error);
  const view = usePhotos((s) => s.view);
  const importError = useLibrary((s) => s.importError);
  const clearImportError = useLibrary((s) => s.clearImportError);
  const empty = project.photoCount === 0;

  useEffect(() => {
    usePhotos.getState().openProject(project.path);
    // The Cull page's bucket does not narrow the Library.
    usePhotos.getState().setScope("");
    // Undo belongs to the project it was made in; the app clears its history too.
    useMarks.getState().reset();
    useFiles.getState().opened(project.path);
  }, [project.path]);
  // An import error belongs to the project it happened in.
  // biome-ignore lint/correctness/useExhaustiveDependencies: clear when the project changes
  useEffect(() => clearImportError, [project.path, clearImportError]);
  useLibraryKeys(!empty && list !== null);

  const error = filterError ?? importError;
  return (
    <section aria-labelledby="page-title" className="relative flex h-full flex-col">
      <PageHeader
        title="Library"
        context={
          <span className="flex min-w-0 items-baseline gap-3 text-base">
            <span className="truncate text-dim">{project.name}</span>
            {!empty && list && (
              <span className="shrink-0 text-dim text-sm tabular-nums">
                {countLine(list.ids.length, project.photoCount)}
              </span>
            )}
          </span>
        }
        actions={
          !empty && (
            <>
              <PhotoSheetButton />
              <ClientListButton />
              <CameraTimesButton />
              <ImportButton />
            </>
          )
        }
      />
      {empty ? (
        <ImportIntro />
      ) : (
        <>
          <LibraryToolbar />
          <MissingBanner />
          {error && (
            <p role="alert" className="px-8 pt-2 text-ember text-xs">
              {error}
            </p>
          )}
          <div className="flex min-h-0 flex-1 flex-col pt-3">{list && <Body list={list} />}</div>
          <MarkToast raised={view === "loupe"} />
          <CameraTimesDialog />
          <ClientListDialog />
          <PhotoSheetDialog />
        </>
      )}
    </section>
  );
}

/** The photos as the grid, the loupe or compare (shared with the Cull page). `empty` is said
 * instead of "No photos match" when nothing is listed and no filter of the person's narrows it. */
export function Body({
  list,
  checks = false,
  empty,
}: {
  list: PhotoColumns;
  checks?: boolean;
  empty?: string;
}) {
  const view = usePhotos((s) => s.view);
  const ownFilter = usePhotos((s) => buildFilter(s.chips, s.typed) !== "");
  if (list.ids.length === 0 && empty && !ownFilter) {
    return <p className="px-8 pt-10 text-mist text-sm">{empty}</p>;
  }
  if (list.ids.length === 0) {
    return (
      <div className="px-8 pt-10">
        <p className="text-mist text-sm">No photos match this filter.</p>
        <button
          type="button"
          onClick={() => usePhotos.getState().clearFilter()}
          className="mt-3 rounded-lg border border-line px-3 py-1.5 text-mist text-sm hover:bg-raised hover:text-ink"
        >
          Clear filter
        </button>
      </div>
    );
  }
  if (view === "loupe") return <Loupe list={list} />;
  if (view === "compare") return <Compare list={list} />;
  return <PhotoGrid list={list} checks={checks} />;
}

function PhotoSheetButton() {
  return (
    <button
      type="button"
      onClick={() => useUi.getState().setLibraryDialog("contact")}
      title="Contact sheet of photos"
      aria-label="Contact sheet of photos"
      className="shrink-0 rounded-lg border border-line p-2 text-mist hover:bg-raised hover:text-ink"
    >
      <FileText className="size-4" aria-hidden="true" />
    </button>
  );
}

function ClientListButton() {
  return (
    <button
      type="button"
      onClick={() => useUi.getState().setLibraryDialog("names")}
      className="flex shrink-0 items-center gap-2 rounded-lg border border-line px-3 py-1.5 text-mist text-sm hover:bg-raised hover:text-ink"
    >
      <ListChecks className="size-4" aria-hidden="true" />
      Client picks
    </button>
  );
}

function CameraTimesButton() {
  return (
    <button
      type="button"
      onClick={() => useUi.getState().setLibraryDialog("cameras")}
      className="flex shrink-0 items-center gap-2 rounded-lg border border-line px-3 py-1.5 text-mist text-sm hover:bg-raised hover:text-ink"
    >
      <Clock className="size-4" aria-hidden="true" />
      Camera times
    </button>
  );
}

function ImportButton() {
  const importing = useJobs((s) => importRunning(s.jobs));
  return (
    <button
      type="button"
      onClick={() => void useLibrary.getState().pickAndImport()}
      disabled={importing}
      className="flex shrink-0 items-center gap-2 rounded-lg border border-line px-3 py-1.5 text-mist text-sm hover:bg-raised hover:text-ink disabled:opacity-45"
    >
      <ImagePlus className="size-4" aria-hidden="true" />
      {importing ? "Importing…" : "Import"}
    </button>
  );
}
