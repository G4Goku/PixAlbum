import type { AppInfo } from "@pixalbum/bindings";
import { useCallback, useEffect, useMemo, useState } from "react";
import { CommandPalette } from "./components/CommandPalette";
import { EmptyPage } from "./components/EmptyPage";
import { NewProjectDialog } from "./components/NewProjectDialog";
import { SettingsDialog } from "./components/SettingsDialog";
import { Sidebar } from "./components/Sidebar";
import { StatusBar } from "./components/StatusBar";
import { loadAppInfo, openLogFolder, perfNote, reportReady } from "./lib/app";
import { pageById } from "./lib/pages";
import { buildPaletteCommands } from "./lib/palette";
import { buildPhotoCommands } from "./lib/palettePhotos";
import { measureGrid } from "./lib/scrollBench";
import { useShortcuts } from "./lib/shortcuts";
import { LibraryPage } from "./pages/library/LibraryPage";
import { followFiles } from "./store/files";
import { followJobs } from "./store/jobs";
import { followLibrary, followPreviews, useLibrary } from "./store/library";
import { followMarks, useMarks } from "./store/marks";
import { usePhotos } from "./store/photos";
import { useProject } from "./store/project";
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
    const photos = usePhotos.getState;
    const marks = useMarks.getState;
    const photoCommands =
      projectName && hasPhotos
        ? buildPhotoCommands({
            mark: (set) => void marks().markCurrent(set),
            undo: () => void marks().undo(),
            redo: () => void marks().redo(),
            undoLabel,
            redoLabel,
            showGrid: toLibrary(() => photos().setView("grid")),
            showLoupe: toLibrary(() => photos().setView("loupe")),
            compare: toLibrary(() => photos().openCompare()),
            selectAll: toLibrary(() => photos().selectAll()),
            cameraTimes: toLibrary(() => useUi.getState().setLibraryDialog("cameras")),
            clientList: toLibrary(() => useUi.getState().setLibraryDialog("names")),
            measureScroll: toLibrary(() => {
              const p = photos();
              p.setView("grid");
              const context = `${p.list?.ids.length ?? 0} photos, thumb size ${p.thumbSize}`;
              void measureGrid(marks().say, perfNote, context);
            }),
          })
        : [];
    const appCommands = buildPaletteCommands({
      goTo,
      openSettings: () => setSettingsOpen(true),
      openLogFolder: openLogs,
      newProject: toLibrary(() => projects.setNewDialogOpen(true)),
      openProject: toLibrary(() => void projects.pickAndOpen()),
      closeProject: toLibrary(() => void projects.close()),
      openRecent: (path) => toLibrary(() => void projects.open(path))(),
      importPhotos: toLibrary(() => void useLibrary.getState().pickAndImport()),
      projectName,
      recent: recent.filter((r) => r.exists),
    });
    return [...photoCommands, ...appCommands];
  }, [goTo, setSettingsOpen, openLogs, projectName, recent, hasPhotos, undoLabel, redoLabel]);

  return (
    <div className="grid h-screen grid-cols-[13.5rem_1fr] grid-rows-[1fr_auto] bg-canvas text-ink">
      <Sidebar />
      <main className="min-w-0 overflow-auto">
        {page === "library" ? <LibraryPage /> : <EmptyPage page={pageById(page)} />}
      </main>
      <StatusBar info={info} project={project} notice={notice} />
      <CommandPalette commands={commands} />
      <SettingsDialog info={info} onOpenLogs={openLogs} />
      <NewProjectDialog />
    </div>
  );
}
