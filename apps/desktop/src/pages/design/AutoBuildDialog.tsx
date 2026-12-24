import { type FormEvent, useEffect, useState } from "react";
import { Dialog } from "../../components/Dialog";
import { spreadsText } from "../../lib/album";
import { albumHasPhotos } from "../../lib/autoBuild";
import { useAlbum } from "../../store/album";
import { useAutoBuild } from "../../store/autoBuild";
import { AutoBuildForm } from "./AutoBuildForm";
import { BuildPreview } from "./BuildPreview";

/** Auto Build for the open album: its spreads are replaced, as one step to undo. */
export function AutoBuildDialog() {
  const open = useAlbum((s) => s.dialog === "build");
  const rebuild = useAlbum((s) => (s.view ? albumHasPhotos(s.view.album) : false));
  const setDialog = useAlbum((s) => s.setDialog);
  return (
    <Dialog
      open={open}
      onClose={() => setDialog(null)}
      title={rebuild ? "Rebuild spreads" : "Auto Build"}
      width="w-[min(52rem,94vw)]"
    >
      <BuildBody rebuild={rebuild} />
    </Dialog>
  );
}

/** Mounted each time the dialog opens, so each build starts from a fresh form and seed. */
function BuildBody({ rebuild }: { rebuild: boolean }) {
  const spreads = useAlbum((s) => s.view?.album.spreads.length ?? 0);
  const ready = useAutoBuild((s) => s.preview !== null && s.problem === null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const event = useAlbum.getState().view?.album.event ?? null;
    void useAutoBuild.getState().start({ kind: "album" }, event);
  }, []);

  const submit = async (e: FormEvent) => {
    e.preventDefault();
    if (!ready || busy) return;
    setBusy(true);
    const built = await useAutoBuild.getState().build();
    setBusy(false);
    if (built) useAlbum.getState().setDialog(null);
  };

  return (
    <form onSubmit={(e) => void submit(e)}>
      <div className="grid max-h-[min(30rem,62vh)] grid-cols-[1fr_15rem] gap-6 overflow-auto px-5 pt-4 pb-4">
        <AutoBuildForm />
        <aside className="border-line/60 border-l pl-5">
          <BuildPreview />
        </aside>
      </div>
      <footer className="flex items-center justify-between gap-3 border-line border-t px-5 py-3.5">
        <p className="text-dim text-xs">
          {rebuild
            ? `Replaces all ${spreadsText(spreads)}. Undo brings them back.`
            : "Undo takes the build back."}
        </p>
        <div className="flex gap-2">
          <button
            type="button"
            onClick={() => useAlbum.getState().setDialog(null)}
            className="rounded-lg px-3.5 py-2 text-mist text-sm hover:bg-line/50 hover:text-ink"
          >
            Cancel
          </button>
          <button
            type="submit"
            disabled={!ready || busy}
            className="rounded-lg bg-gold px-4 py-2 font-medium text-canvas text-sm hover:bg-sunbeam disabled:cursor-not-allowed disabled:opacity-45"
          >
            {rebuild ? "Rebuild spreads" : "Build album"}
          </button>
        </div>
      </footer>
    </form>
  );
}
