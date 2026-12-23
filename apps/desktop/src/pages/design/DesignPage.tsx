import { useEffect } from "react";
import { EmptyPage } from "../../components/EmptyPage";
import { pageById } from "../../lib/pages";
import { useAlbum } from "../../store/album";
import { useProject } from "../../store/project";
import { AlbumEditor } from "./AlbumEditor";
import { AlbumList } from "./AlbumList";
import { NewAlbumWizard } from "./NewAlbumWizard";
import { useDesignKeys } from "./useDesignKeys";
import { VersionsDialog } from "./VersionsDialog";

/** Design: the project's albums, or the open album's spreads. Needs an open project. */
export function DesignPage() {
  const project = useProject((s) => s.current);
  const path = project?.path ?? null;
  const view = useAlbum((s) => s.view);
  useDesignKeys(view !== null);

  useEffect(() => {
    if (!path) return;
    const a = useAlbum.getState();
    void a.load();
    void a.loadCatalog();
  }, [path]);

  if (!project) return <EmptyPage page={pageById("design")} />;
  return (
    <>
      {view ? <AlbumEditor view={view} /> : <AlbumList projectName={project.name} />}
      <NewAlbumWizard />
      <VersionsDialog />
    </>
  );
}
