import type { ProjectInfo } from "@pixalbum/bindings";
import { useEffect } from "react";
import { EmptyPage } from "../../components/EmptyPage";
import { PageHeader } from "../../components/PageHeader";
import { bucketById } from "../../lib/cull";
import { pageById } from "../../lib/pages";
import { useCull } from "../../store/cull";
import { useMarks } from "../../store/marks";
import { usePhotos } from "../../store/photos";
import { useProject } from "../../store/project";
import { useUi } from "../../store/ui";
import { Body } from "../library/LibraryHome";
import { LibraryToolbar } from "../library/LibraryToolbar";
import { MarkToast } from "../library/MarkToast";
import { useLibraryKeys } from "../library/useLibraryKeys";
import { CullActions } from "./CullActions";
import { CullRail } from "./CullRail";

/** Cull: the photo checks' buckets beside the Library's grid, loupe and compare. */
export function CullPage() {
  const current = useProject((s) => s.current);
  if (!current) {
    return <EmptyPage page={pageById("cull")} onAction={() => useUi.getState().goTo("library")} />;
  }
  return <CullHome project={current} />;
}

function CullHome({ project }: { project: ProjectInfo }) {
  const list = usePhotos((s) => s.list);
  const error = usePhotos((s) => s.error);
  const view = usePhotos((s) => s.view);
  const bucket = useCull((s) => s.bucket);
  const countError = useCull((s) => s.error);
  const empty = project.photoCount === 0;

  useEffect(() => {
    usePhotos.getState().openProject(project.path);
    useMarks.getState().reset();
    const cull = useCull.getState();
    cull.open(cull.bucket);
  }, [project.path]);
  // Every change to the list (marks, checks, imports) may move photos between buckets.
  useEffect(() => {
    void list;
    useCull.getState().recount();
  }, [list]);
  useLibraryKeys(!empty && list !== null);

  const open = bucketById(bucket);
  return (
    <section aria-labelledby="page-title" className="relative flex h-full flex-col">
      <PageHeader
        title="Cull"
        context={
          <span className="flex min-w-0 items-baseline gap-3 text-base">
            <span className="truncate text-dim">{project.name}</span>
            <span className="shrink-0 text-dim text-sm">{open.label}</span>
          </span>
        }
      />
      {empty ? (
        <p className="px-8 pt-6 text-mist text-sm">
          Import photos in the Library first. PixAlbum checks each one for focus, exposure, noise
          and near-duplicates once its preview is made.
        </p>
      ) : (
        <div className="flex min-h-0 flex-1">
          <CullRail />
          <div className="flex min-w-0 flex-1 flex-col">
            <LibraryToolbar />
            <CullActions />
            {(error ?? countError) && (
              <p role="alert" className="px-8 pt-2 text-ember text-xs">
                {error ?? countError}
              </p>
            )}
            <div className="flex min-h-0 flex-1 flex-col pt-3">
              {list && <Body list={list} checks empty={open.empty} />}
            </div>
          </div>
        </div>
      )}
      <MarkToast raised={view === "loupe"} />
    </section>
  );
}
