import type { AppInfo } from "@pixalbum/bindings";
import { useCallback, useEffect, useMemo, useState } from "react";
import { CommandPalette } from "./components/CommandPalette";
import { EmptyPage } from "./components/EmptyPage";
import { HelpDialog } from "./components/HelpDialog";
import { NewProjectDialog } from "./components/NewProjectDialog";
import { SettingsDialog } from "./components/SettingsDialog";
import { Sidebar } from "./components/Sidebar";
import { StatusBar } from "./components/StatusBar";
import { loadAppInfo, openLogFolder, perfNote, reportReady } from "./lib/app";
import { albumHasPhotos } from "./lib/autoBuild";
import { buildCullCommands } from "./lib/cull";
import { pageById } from "./lib/pages";
import { buildPaletteCommands } from "./lib/palette";
import { buildAlbumCommands } from "./lib/paletteDesign";
import { buildExportCommands } from "./lib/paletteExport";
import { buildPhotoCommands } from "./lib/palettePhotos";
import { measureGrid } from "./lib/scrollBench";
import { useShortcuts } from "./lib/shortcuts";
import { CullPage } from "./pages/cull/CullPage";
import { DesignPage } from "./pages/design/DesignPage";
import { useSpreadCommands } from "./pages/design/editor/useSpreadCommands";
import { ExportPage } from "./pages/export/ExportPage";
import { LibraryPage } from "./pages/library/LibraryPage";
import { useAlbum } from "./store/album";
import { followAlbums } from "./store/albumEvents";
import { useCarousel } from "./store/carousel";
import { followComments, nextComment, useComments } from "./store/comments";
import { useContactSheet } from "./store/contactSheet";
import { addCover, openCover, removeCover } from "./store/cover";
import { useCull } from "./store/cull";
import { useEditor } from "./store/editor";
import { useExport } from "./store/exportPage";
import { followFiles } from "./store/files";
import { followJobs } from "./store/jobs";
import { followLibrary, followPreviews, useLibrary } from "./store/library";
import { followMarks, useMarks } from "./store/marks";
import { usePanels } from "./store/panels";
import { usePhotos } from "./store/photos";
import { useProject } from "./store/project";
import { useProofs } from "./store/proofs";
import { useReflow } from "./store/reflow";
import { useSample } from "./store/sample";
import { useShare } from "./store/share";
import { useUi } from "./store/ui";

export function App() {
  const page = useUi((s) => s.page);
  const density = useUi((s) => s.density);
  const goTo = useUi((s) => s.goTo);
  const setSettingsOpen = useUi((s) => s.setSettingsOpen);
  const project = useProject((s) => s.current);
  // The palette rebuilds when the name changes, not on every photo count update.
  const projectName = project?.name ?? null;
  const recent = useProject((s) => s.recent);
  const hasPhotos = usePhotos((s) => (s.list?.ids.length ?? 0) > 0);
  const undoLabel = useMarks((s) => s.undoLabel);
  const redoLabel = useMarks((s) => s.redoLabel);
  const albums = useAlbum((s) => s.list);
  const albumId = useAlbum((s) => s.view?.album.id ?? null);
  const hasComments = useComments((s) => s.counts.size > 0);
  const sharing = useShare((s) => s.view !== null);
  const albumName = useAlbum((s) => s.view?.album.name ?? null);
  const albumUndo = useAlbum((s) => s.view?.undo ?? null);
  const albumRedo = useAlbum((s) => s.view?.redo ?? null);
  const spreadsSelected = useAlbum((s) => s.selection.length > 0);
  const albumBuilt = useAlbum((s) => (s.view ? albumHasPhotos(s.view.album) : false));
  const editingSpread = useEditor((s) => s.spreadId !== null);
  const coverId = useAlbum((s) => s.view?.album.cover?.spread.id ?? null);
  const onCover = useEditor((s) => coverId !== null && s.spreadId === coverId);
  const spreadCommands = useSpreadCommands(page === "design");
  const full = usePanels((s) => s.full);
  const smallMenu = usePanels((s) => s.smallMenu);
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  useShortcuts();

  useEffect(() => {
    document.documentElement.dataset.density = density;
  }, [density]);

  useEffect(() => {
    loadAppInfo()
      .then(setInfo)
      .catch((err: unknown) => setNotice(`Could not read app info: ${String(err)}`));
    void useProject.getState().load();
    reportReady();
  }, []);

  // The app stops a shared proof with its project; read whether one is still shared.
  const projectPath = project?.path ?? null;
  useEffect(() => {
    if (projectPath !== undefined) void useShare.getState().load();
  }, [projectPath]);

  useEffect(() => {
    const stops: (() => void)[] = [];
    let unmounted = false;
    const follow = (start: () => Promise<() => void>, what: string) => {
      start()
        .then((unlisten) => {
          if (unmounted) unlisten();
          else stops.push(unlisten);
        })
        .catch((err: unknown) => setNotice(`Could not follow ${what}: ${String(err)}`));
    };
    follow(followJobs, "background jobs");
    follow(followLibrary, "library changes");
    follow(followPreviews, "preview updates");
    follow(() => followMarks(setNotice), "marks");
    follow(followFiles, "photo files");
    follow(followAlbums, "album saving");
    follow(followComments, "client comments");
    return () => {
      unmounted = true;
      for (const stop of stops) stop();
    };
  }, []);

  const openLogs = useCallback(() => {
    void openLogFolder().then(setNotice);
  }, []);

  const commands = useMemo(() => {
    const projects = useProject.getState();
    const toLibrary = (then: () => void) => () => {
      goTo("library");
      then();
    };
    // Photo views work on the Cull page too; elsewhere they open the Library.
    const toPhotos = (then: () => void) => () => {
      if (page !== "cull") goTo("library");
      then();
    };
    const photos = usePhotos.getState;
    const marks = useMarks.getState;
    const album = useAlbum.getState;
    const toDesign = (then: () => void) => () => {
      goTo("design");
      then();
    };
    const onDesign = page === "design";
    const photoCommands =
      projectName && hasPhotos
        ? buildPhotoCommands({
            mark: (set) => void marks().markCurrent(set),
            undo: () => void marks().undo(),
            redo: () => void marks().redo(),
            undoLabel,
            redoLabel,
            showGrid: toPhotos(() => photos().setView("grid")),
            showLoupe: toPhotos(() => photos().setView("loupe")),
            compare: toPhotos(() => photos().openCompare()),
            selectAll: toPhotos(() => photos().selectAll()),
            cameraTimes: toLibrary(() => useUi.getState().setLibraryDialog("cameras")),
            clientList: toLibrary(() => useUi.getState().setLibraryDialog("names")),
            contactSheet: toLibrary(() => useUi.getState().setLibraryDialog("contact")),
            measureScroll: toLibrary(() => {
              const p = photos();
              p.setView("grid");
              const context = `${p.list?.ids.length ?? 0} photos, thumb size ${p.thumbSize}`;
              void measureGrid(marks().say, perfNote, context);
            }),
          })
        : [];
    // Ctrl+Z belongs to the album on the Design page, so marks' undo shows no shortcut there.
    const photoList = onDesign
      ? photoCommands.map((c) =>
          c.id === "photos.undo" || c.id === "photos.redo" ? { ...c, shortcut: undefined } : c,
        )
      : photoCommands;
    const albumCommands = projectName
      ? buildAlbumCommands({
          newAlbum: toDesign(() => album().setDialog("wizard")),
          albums: albums ?? [],
          openAlbum: (id) => toDesign(() => void album().open(id))(),
          open: albumId && albumName ? { id: albumId, name: albumName } : null,
          undoLabel: albumUndo,
          redoLabel: albumRedo,
          undo: toDesign(() => void album().undo()),
          redo: toDesign(() => void album().redo()),
          hasSelection: spreadsSelected,
          addSpread: toDesign(() => void album().addSpread()),
          duplicate: toDesign(() => void album().duplicateSelected()),
          remove: toDesign(() => void album().deleteSelected()),
          versions: toDesign(() => album().setDialog("versions")),
          hasCover: coverId !== null,
          onCover,
          addCover: toDesign(() => void addCover()),
          openCover: toDesign(openCover),
          removeCover: toDesign(() => void removeCover()),
          copySize: toDesign(() => {
            const open = album().view?.album;
            if (open) useReflow.getState().start(open);
          }),
          autoBuild: editingSpread ? null : toDesign(() => album().setDialog("build")),
          rebuild: albumBuilt,
          closeAlbum: toDesign(() => void album().close()),
          keys: onDesign,
        })
      : [];
    const toExport = (then: (album: string) => Promise<void>) => () => {
      goTo("export");
      if (albumId) void then(albumId);
    };
    const exp = useExport.getState;
    const exportCommands = projectName
      ? buildExportCommands({
          albumOpen: albumId !== null,
          exportAlbum: toExport((id) => exp().exportAlbum(id)),
          checkAlbum: toExport((id) => exp().load(id)),
          showExports: toExport((id) =>
            exp()
              .load(id)
              .then(() => exp().showFiles()),
          ),
          makeProof: toExport((id) =>
            useProofs
              .getState()
              .make(id)
              .then(() => undefined),
          ),
          showProof: toExport(async (id) => {
            const proofs = useProofs.getState();
            await proofs.load(id);
            const latest = useProofs.getState().rounds?.[0];
            if (latest) await proofs.showFolder(latest.n);
          }),
          importComments: () => {
            if (!albumId) return;
            void useComments
              .getState()
              .importFile(albumId)
              .then((line) => {
                if (line)
                  useAlbum.setState((s) => ({ message: line, messageKey: s.messageKey + 1 }));
              });
          },
          hasComments,
          nextComment: () => {
            goTo("design");
            nextComment();
          },
          sharing,
          shareProof: toExport((id) =>
            useShare
              .getState()
              .start(id)
              .then(() => undefined),
          ),
          stopShare: () => void useShare.getState().stop(),
          makeCarousel: toExport(async () => {
            const open = useAlbum.getState().view?.album;
            if (open) await useCarousel.getState().make(open);
          }),
          makeContactSheet: toExport(async () => {
            const open = useAlbum.getState().view?.album;
            if (open) await useContactSheet.getState().makeOfAlbum(open);
          }),
        })
      : [];
    const appCommands = buildPaletteCommands({
      goTo,
      openSettings: () => setSettingsOpen(true),
      openHelp: () => useUi.getState().setHelpOpen(true),
      smallMenu,
      toggleMenu: () => usePanels.getState().toggleMenu(),
      openSample: toLibrary(() => void useSample.getState().open()),
      openLogFolder: openLogs,
      newProject: toLibrary(() => projects.setNewDialogOpen(true)),
      openProject: toLibrary(() => void projects.pickAndOpen()),
      closeProject: toLibrary(() => void projects.close()),
      openRecent: (path) => toLibrary(() => void projects.open(path))(),
      importPhotos: toLibrary(() => void useLibrary.getState().pickAndImport()),
      projectName,
      recent: recent.filter((r) => r.exists),
    });
    const cullCommands = projectName
      ? buildCullCommands((bucket) => {
          goTo("cull");
          useCull.getState().open(bucket);
        })
      : [];
    return [
      ...photoList,
      ...cullCommands,
      ...spreadCommands,
      ...albumCommands,
      ...exportCommands,
      ...appCommands,
    ];
  }, [
    goTo,
    setSettingsOpen,
    openLogs,
    projectName,
    recent,
    hasPhotos,
    undoLabel,
    redoLabel,
    page,
    albums,
    albumId,
    albumName,
    albumUndo,
    albumRedo,
    spreadsSelected,
    albumBuilt,
    editingSpread,
    coverId,
    onCover,
    spreadCommands,
    hasComments,
    sharing,
    smallMenu,
  ]);

  return (
    <div
      className={`grid h-screen bg-canvas text-ink ${
        full
          ? "grid-cols-1 grid-rows-1"
          : `grid-rows-[1fr_auto] ${smallMenu ? "grid-cols-[3.5rem_1fr]" : "grid-cols-[13.5rem_1fr]"}`
      }`}
    >
      {!full && <Sidebar />}
      <main className="min-w-0 overflow-auto">
        {page === "library" ? (
          <LibraryPage />
        ) : page === "design" ? (
          <DesignPage />
        ) : page === "export" ? (
          <ExportPage />
        ) : page === "cull" ? (
          <CullPage />
        ) : (
          <EmptyPage page={pageById(page)} />
        )}
      </main>
      {!full && <StatusBar info={info} project={project} notice={notice} />}
      <CommandPalette commands={commands} />
      <SettingsDialog info={info} onOpenLogs={openLogs} />
      <HelpDialog info={info} onOpenLogs={openLogs} />
      <NewProjectDialog />
    </div>
  );
}
