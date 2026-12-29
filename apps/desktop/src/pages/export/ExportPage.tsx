import type { AlbumView_Serialize as AlbumView } from "@pixalbum/bindings";
import { useEffect, useState } from "react";
import { EmptyPage } from "../../components/EmptyPage";
import { PageHeader } from "../../components/PageHeader";
import { spreadsText } from "../../lib/album";
import { groupIssues, settingsProblem, spreadNumbers } from "../../lib/exportSettings";
import { pageById } from "../../lib/pages";
import { useAlbum } from "../../store/album";
import { useCarousel } from "../../store/carousel";
import { useContactSheet } from "../../store/contactSheet";
import { useExport } from "../../store/exportPage";
import { useJobs } from "../../store/jobs";
import { useProject } from "../../store/project";
import { useProofs } from "../../store/proofs";
import { useUi } from "../../store/ui";
import { CarouselPanel } from "./CarouselPanel";
import { CheckList } from "./CheckList";
import { ContactSheetPanel } from "./ContactSheetPanel";
import { ExportForm } from "./ExportForm";
import { ExportStatus } from "./ExportStatus";
import { PrintSheet } from "./PrintSheet";
import { ProofPanel } from "./ProofPanel";

const goldButton =
  "rounded-lg bg-gold px-4 py-2 font-medium text-canvas text-sm hover:bg-sunbeam disabled:cursor-not-allowed disabled:opacity-45";
const quietButton = "text-gold text-sm hover:text-sunbeam";

/** Export: the open album's print settings, its check, and the export itself. */
export function ExportPage() {
  const project = useProject((s) => s.current);
  const path = project?.path ?? null;
  const view = useAlbum((s) => s.view);
  const [choosing, setChoosing] = useState(false);

  useEffect(() => {
    if (path) void useAlbum.getState().load();
    else {
      useExport.getState().reset();
      useProofs.getState().reset();
      useCarousel.getState().reset();
      useContactSheet.getState().reset();
    }
  }, [path]);

  if (!project) return <EmptyPage page={pageById("export")} />;
  if (!view || choosing) {
    return <AlbumChooser current={view} onDone={() => setChoosing(false)} />;
  }
  return <ExportView view={view} onChooseAlbum={() => setChoosing(true)} />;
}

function ExportView({ view, onChooseAlbum }: { view: AlbumView; onChooseAlbum: () => void }) {
  const album = view.album;
  const settings = useExport((s) => s.settings);
  const loadedFor = useExport((s) => s.albumId);
  const error = useExport((s) => s.error);
  const designSelection = useAlbum((s) => s.selection);
  const spreadIds = album.spreads.map((s) => s.id);

  // Checks again whenever the album changes, and each time the page shows.
  useEffect(() => {
    void useExport.getState().load(album.id);
  }, [album]);

  const ready = settings !== null && loadedFor === album.id;
  return (
    <section aria-labelledby="page-title" className="flex h-full flex-col">
      <PageHeader
        title="Export"
        context={
          <span className="flex min-w-0 items-baseline gap-3 text-sm">
            <span className="truncate text-mist">{album.name}</span>
            <button type="button" onClick={onChooseAlbum} className={quietButton}>
              Other album
            </button>
          </span>
        }
        actions={<ExportButton />}
      />
      {error && (
        <p role="alert" className="mx-8 mb-4 text-ember text-sm">
          {error}
        </p>
      )}
      <div className="min-h-0 flex-1 overflow-auto">
        {ready && (
          <div className="grid grid-cols-1 gap-x-14 gap-y-10 px-8 pb-12 lg:grid-cols-[25rem_minmax(0,1fr)]">
            <ExportForm
              spreadIds={spreadIds}
              pagesPerSpread={album.preset.pagesPerSpread}
              hasCover={Boolean(album.cover)}
              designSelection={designSelection}
            />
            <div className="flex min-w-0 flex-col gap-9">
              <PrintSheet
                album={album}
                settings={settings}
                numbers={spreadNumbers(settings.spreads, spreadIds)}
              />
              <ExportStatus />
              <CheckList album={album} />
              <ProofPanel albumId={album.id} />
              <CarouselPanel album={album} />
              <ContactSheetPanel album={album} />
            </div>
          </div>
        )}
      </div>
    </section>
  );
}

/** Starts the export; off while settings are incomplete, problems remain or one is running. */
function ExportButton() {
  const settings = useExport((s) => s.settings);
  const issues = useExport((s) => s.issues);
  const start = useExport((s) => s.start);
  const running = useJobs((s) => s.jobs.some((j) => j.kind === "export" && j.state === "running"));
  const problem = settings ? settingsProblem(settings) : "Loading the settings…";
  const errors = issues ? groupIssues(issues).errors.length : 0;
  const why = running
    ? "An export is running."
    : (problem ?? (errors > 0 ? "Fix the problems the check found first." : undefined));
  return (
    <button
      type="button"
      onClick={() => void start()}
      disabled={why !== undefined || issues === null}
      title={why}
      className={goldButton}
    >
      Export album
    </button>
  );
}

/** The project's albums, to pick the one to export. */
function AlbumChooser({ current, onDone }: { current: AlbumView | null; onDone: () => void }) {
  const list = useAlbum((s) => s.list);
  const open = useAlbum((s) => s.open);
  const goTo = useUi((s) => s.goTo);
  const pick = (id: string) => {
    onDone();
    if (id !== current?.album.id) void open(id);
  };
  return (
    <section aria-labelledby="page-title" className="flex h-full flex-col">
      <PageHeader
        title="Export"
        context={
          current && (
            <button type="button" onClick={onDone} className={quietButton}>
              Back to {current.album.name}
            </button>
          )
        }
      />
      <div className="min-h-0 flex-1 overflow-auto px-8 pb-10">
        {list !== null && list.length === 0 ? (
          <div className="max-w-[34rem] pt-[9vh]">
            <h2 className="font-medium text-[1.3125rem] tracking-[-0.01em]">No albums yet</h2>
            <p className="mt-2 text-[0.9375rem] text-mist leading-relaxed">
              Design an album first; it comes here to be checked and sent to print.
            </p>
            <button type="button" onClick={() => goTo("design")} className={`mt-7 ${goldButton}`}>
              Go to Design
            </button>
          </div>
        ) : (
          <>
            <h2 className="mb-4 text-mist text-sm">Choose the album to export</h2>
            <ul className="grid max-w-[52rem] grid-cols-[repeat(auto-fill,minmax(15rem,1fr))] gap-3">
              {(list ?? []).map((a) => (
                <li key={a.id}>
                  <button
                    type="button"
                    onClick={() => pick(a.id)}
                    aria-current={a.id === current?.album.id}
                    className="w-full rounded-lg border border-line bg-panel px-4 py-3 text-left hover:border-mist/35 aria-[current=true]:border-gold/70"
                  >
                    <span className="block truncate font-medium text-[0.9375rem]">{a.name}</span>
                    {a.problem ? (
                      <span className="mt-1 block text-ember text-xs">
                        Could not be read. Opening it restores its latest version.
                      </span>
                    ) : (
                      <span className="mt-1 block truncate text-dim text-xs">
                        {a.preset.name}, {spreadsText(a.spreads)}
                      </span>
                    )}
                  </button>
                </li>
              ))}
            </ul>
          </>
        )}
      </div>
    </section>
  );
}
