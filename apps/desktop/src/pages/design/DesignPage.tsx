import { useEffect } from "react";
import { EmptyPage } from "../../components/EmptyPage";
import { Toast } from "../../components/Toast";
import { pageById } from "../../lib/pages";
import { useAlbum } from "../../store/album";
import { useEditor } from "../../store/editor";
import { useFonts } from "../../store/fonts";
import { useLooks } from "../../store/looks";
import { useShownPanels } from "../../store/panels";
import { useProject } from "../../store/project";
import { AlbumEditor } from "./AlbumEditor";
import { AlbumList } from "./AlbumList";
import { AutoBuildDialog } from "./AutoBuildDialog";
import { SpreadEditor } from "./editor/SpreadEditor";
import { useEditorKeys } from "./editor/useEditorKeys";
import { NewAlbumWizard } from "./NewAlbumWizard";
import { ReflowDialog } from "./ReflowDialog";
import { useDesignKeys } from "./useDesignKeys";
import { VersionsDialog } from "./VersionsDialog";

/** Design: the project's albums, the open album's spreads, or one spread in the editor. */
export function DesignPage() {
  const project = useProject((s) => s.current);
  const path = project?.path ?? null;
  const view = useAlbum((s) => s.view);
  const spreadId = useEditor((s) => s.spreadId);
  const message = useAlbum((s) => s.message);
  const messageKey = useAlbum((s) => s.messageKey);
  const editing = view !== null && spreadId !== null;
  const strip = useShownPanels().strip;
  useDesignKeys(view !== null && !editing);
  useEditorKeys(editing);

  useEffect(() => {
    if (!path) return;
    const a = useAlbum.getState();
    void a.load();
    void a.loadCatalog();
    void useLooks.getState().load();
    void useFonts.getState().load();
  }, [path]);

  if (!project) return <EmptyPage page={pageById("design")} />;
  // One toast for the list, the spreads and the editor, so switching never shows an old one.
  return (
    <div className="relative h-full">
      {view && spreadId !== null ? (
        <SpreadEditor view={view} spreadId={spreadId} />
      ) : view ? (
        <AlbumEditor view={view} />
      ) : (
        <AlbumList projectName={project.name} />
      )}
      <NewAlbumWizard />
      <VersionsDialog />
      <ReflowDialog />
      {view && spreadId === null && <AutoBuildDialog />}
      <Toast message={message} messageKey={messageKey} raised={editing && strip} />
    </div>
  );
}
