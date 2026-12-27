import type { AlbumView_Serialize as AlbumView } from "@pixalbum/bindings";
import { Book, Check, History, LayoutGrid, Redo2, Undo2, WandSparkles, X } from "lucide-react";
import { useState } from "react";
import { PageHeader } from "../../components/PageHeader";
import { BINDING_NAMES, spreadsText } from "../../lib/album";
import { shortcutKeys } from "../../lib/shortcuts";
import { isSaved, useAlbum } from "../../store/album";
import { addCover, openCover } from "../../store/cover";
import { SpreadGrid } from "./SpreadGrid";

/** An open album: its name, size and save state, undo and redo, its cover, versions, and the spreads. */
export function AlbumEditor({ view }: { view: AlbumView }) {
  const notice = useAlbum((s) => s.notice);
  const dismissNotice = useAlbum((s) => s.dismissNotice);
  const { album, undo, redo } = view;

  return (
    <section aria-labelledby="page-title" className="relative flex h-full flex-col">
      <PageHeader
        title={<AlbumTitle name={album.name} />}
        actions={
          <Actions
            undo={undo}
            redo={redo}
            cover={album.cover !== undefined && album.cover !== null}
          />
        }
      />
      <p className="-mt-3 mb-5 flex flex-wrap items-baseline gap-x-5 gap-y-1 px-8 text-dim text-sm">
        <span>{album.preset.name}</span>
        <span>{BINDING_NAMES[album.preset.binding]}</span>
        <span>{spreadsText(album.spreads.length)}</span>
        <SaveState />
      </p>
      {notice && (
        <div
          role="status"
          className="mx-8 mb-4 flex items-start gap-3 rounded-lg border border-ember/50 bg-ember/10 px-4 py-3 text-sm"
        >
          <p className="flex-1 text-ink">{notice}</p>
          <button
            type="button"
            onClick={dismissNotice}
            aria-label="Dismiss"
            className="rounded p-0.5 text-dim hover:text-ink"
          >
            <X className="size-4" aria-hidden="true" />
          </button>
        </div>
      )}
      <div data-scroll="" className="min-h-0 flex-1 overflow-auto">
        <SpreadGrid view={view} />
      </div>
    </section>
  );
}

/** The album name; click it to rename (Enter keeps, Esc cancels). */
function AlbumTitle({ name }: { name: string }) {
  const rename = useAlbum((s) => s.rename);
  const [editing, setEditing] = useState(false);
  const [text, setText] = useState(name);

  if (!editing) {
    return (
      <button
        type="button"
        title="Rename the album"
        onClick={() => {
          setText(name);
          setEditing(true);
        }}
        className="-mx-1.5 block max-w-[min(28rem,calc(100%+0.75rem))] truncate rounded-md px-1.5 text-left hover:bg-line/40"
      >
        {name}
      </button>
    );
  }
  const done = (keep: boolean) => {
    setEditing(false);
    if (keep) void rename(text);
  };
  return (
    <input
      // biome-ignore lint/a11y/noAutofocus: the field appears because the user asked to rename.
      autoFocus
      aria-label="Album name"
      value={text}
      maxLength={120}
      spellCheck={false}
      onChange={(e) => setText(e.target.value)}
      onBlur={() => done(true)}
      onKeyDown={(e) => {
        if (e.key === "Enter") done(true);
        if (e.key === "Escape") {
          e.preventDefault();
          done(false);
        }
      }}
      className="-mx-1.5 w-[28rem] max-w-full rounded-md bg-canvas/70 px-1.5 font-semibold text-[1.75rem] text-ink outline-1 outline-gold"
    />
  );
}

/** "Saved", "Saving…" or "Not saved" (with the reason on hover). */
export function SaveState() {
  const saved = useAlbum(isSaved);
  const problem = useAlbum((s) => s.saveProblem);
  if (problem) {
    return (
      <span title={problem} className="text-ember">
        Not saved
      </span>
    );
  }
  return saved ? (
    <span className="flex items-center gap-1">
      <Check className="size-3.5" aria-hidden="true" />
      Saved
    </span>
  ) : (
    <span>Saving…</span>
  );
}

const TEXT_BUTTON =
  "flex items-center gap-2 rounded-lg border border-line bg-panel px-3 py-1.5 text-mist text-sm hover:text-ink";

function Actions({
  undo,
  redo,
  cover,
}: {
  undo: string | null;
  redo: string | null;
  cover: boolean;
}) {
  const a = useAlbum.getState;
  return (
    <>
      <UndoRedo undo={undo} redo={redo} />
      <button
        type="button"
        onClick={() => (cover ? openCover() : void addCover())}
        title={
          cover
            ? "Open the cover"
            : "Add a photo-wrap cover, with the spine worked out from the spreads"
        }
        className={TEXT_BUTTON}
      >
        <Book className="size-4" aria-hidden="true" />
        {cover ? "Cover" : "Add a cover"}
      </button>
      <button type="button" onClick={() => a().setDialog("build")} className={TEXT_BUTTON}>
        <WandSparkles className="size-4" aria-hidden="true" />
        Auto Build
      </button>
      <button type="button" onClick={() => a().setDialog("versions")} className={TEXT_BUTTON}>
        <History className="size-4" aria-hidden="true" />
        Versions
      </button>
      <button type="button" onClick={() => void a().close()} className={TEXT_BUTTON}>
        <LayoutGrid className="size-4" aria-hidden="true" />
        All albums
      </button>
    </>
  );
}

/** Undo and redo buttons, named after the change they would undo or redo. */
export function UndoRedo({ undo, redo }: { undo: string | null; redo: string | null }) {
  const a = useAlbum.getState;
  const mod = shortcutKeys("Mod")[0];
  const icon =
    "rounded-lg border border-line bg-panel p-2 text-mist hover:text-ink disabled:cursor-not-allowed disabled:opacity-40";
  return (
    <>
      <button
        type="button"
        disabled={!undo}
        onClick={() => void a().undo()}
        title={undo ? `Undo: ${undo} (${mod}+Z)` : "Nothing to undo"}
        aria-label={undo ? `Undo: ${undo}` : "Undo"}
        className={icon}
      >
        <Undo2 className="size-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        disabled={!redo}
        onClick={() => void a().redo()}
        title={redo ? `Redo: ${redo} (${mod}+Shift+Z)` : "Nothing to redo"}
        aria-label={redo ? `Redo: ${redo}` : "Redo"}
        className={icon}
      >
        <Redo2 className="size-4" aria-hidden="true" />
      </button>
    </>
  );
}
