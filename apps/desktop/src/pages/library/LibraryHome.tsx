import type { ProjectInfo } from "@pixalbum/bindings";
import { ImagePlus, Images } from "lucide-react";
import { useEffect } from "react";
import { PageHeader } from "../../components/PageHeader";
import { lastImport } from "../../lib/jobs";
import { importRunning, photoCountLine } from "../../lib/library";
import { useJobs } from "../../store/jobs";
import { useLibrary } from "../../store/library";
import { useUi } from "../../store/ui";

/** The Library page with a project open: import photos. The photo grid replaces the count next. */
export function LibraryHome({ project }: { project: ProjectInfo }) {
  const importSubfolders = useUi((s) => s.importSubfolders);
  const setImportSubfolders = useUi((s) => s.setImportSubfolders);
  const importing = useJobs((s) => importRunning(s.jobs));
  const lastResult = useJobs((s) => (importing ? null : lastImport(s.jobs)));
  const error = useLibrary((s) => s.importError);
  const pickAndImport = useLibrary((s) => s.pickAndImport);
  const clearImportError = useLibrary((s) => s.clearImportError);
  const empty = project.photoCount === 0;
  const Icon = empty ? ImagePlus : Images;

  // An error belongs to the project it happened in.
  // biome-ignore lint/correctness/useExhaustiveDependencies: clear when the project changes
  useEffect(() => clearImportError, [project.path, clearImportError]);

  return (
    <section aria-labelledby="page-title" className="flex h-full flex-col">
      <PageHeader
        title="Library"
        context={<span className="truncate text-base text-dim">{project.name}</span>}
      />

      <div className="flex-1 px-8 pt-[11vh] pb-10">
        <div className="max-w-[34rem]">
          <Icon className="size-7 text-dim" strokeWidth={1.5} aria-hidden="true" />
          <h2 className="mt-5 font-medium text-[1.3125rem] tracking-[-0.01em]">
            {empty ? "Add the event's photos" : photoCountLine(project.photoCount)}
          </h2>
          <p className="mt-2 text-[0.9375rem] text-mist leading-relaxed">
            {empty
              ? "Choose the folders from the shoot. PixAlbum reads the photos where they are, copies nothing and never changes them. Photos already in the project are skipped, so importing a card twice is safe."
              : "Browsing, rating and picking come in the next update. You can keep adding folders: photos already in the project are skipped."}
          </p>
          <div className="mt-7 flex flex-wrap items-center gap-x-5 gap-y-3">
            <button
              type="button"
              onClick={() => void pickAndImport()}
              disabled={importing}
              className="rounded-lg bg-gold px-4 py-2 font-medium text-canvas text-sm hover:bg-sunbeam disabled:opacity-45"
            >
              {importing ? "Importing…" : empty ? "Import photos" : "Import more photos"}
            </button>
            <label className="flex cursor-pointer items-center gap-2 text-mist text-sm">
              <input
                type="checkbox"
                checked={importSubfolders}
                onChange={(e) => setImportSubfolders(e.target.checked)}
                className="size-4 accent-gold"
              />
              Include subfolders
            </label>
          </div>
          {error && (
            <p role="alert" className="mt-4 text-ember text-sm">
              {error}
            </p>
          )}
          {importing && (
            <p className="mt-4 text-dim text-xs">
              Progress shows in the status bar, where you can also cancel.
            </p>
          )}
          {lastResult && (
            <p
              className={`mt-4 text-sm ${lastResult.state === "failed" ? "text-ember" : "text-mist"}`}
            >
              Last import: {lastResult.message}
            </p>
          )}
        </div>
      </div>
    </section>
  );
}
