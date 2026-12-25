import type { AlbumSummary_Serialize as AlbumSummary } from "@pixalbum/bindings";
import { Copy, LayoutPanelLeft, Trash2 } from "lucide-react";
import { useState } from "react";
import { Dialog } from "../../components/Dialog";
import { PageHeader } from "../../components/PageHeader";
import { spreadAspect, spreadsText } from "../../lib/album";
import { formatOpened } from "../../lib/time";
import { useAlbum } from "../../store/album";
import { useReflow } from "../../store/reflow";
import { SpreadShape } from "./SpreadShape";

const goldButton =
  "rounded-lg bg-gold px-4 py-2 font-medium text-canvas text-sm hover:bg-sunbeam disabled:cursor-not-allowed disabled:opacity-45";

/** The project's albums, last changed first, with New album. */
export function AlbumList({ projectName }: { projectName: string }) {
  const list = useAlbum((s) => s.list);
  const error = useAlbum((s) => s.error);
  const setDialog = useAlbum((s) => s.setDialog);
  const [doomed, setDoomed] = useState<AlbumSummary | null>(null);
  const newAlbum = (
    <button type="button" onClick={() => setDialog("wizard")} className={goldButton}>
      New album
    </button>
  );

  return (
    <section aria-labelledby="page-title" className="relative flex h-full flex-col">
      <PageHeader
        title="Design"
        context={<span className="text-dim text-sm">{projectName}</span>}
        actions={list && list.length > 0 ? newAlbum : undefined}
      />
      {error && (
        <p role="alert" className="mx-8 mb-4 text-ember text-sm">
          {error}
        </p>
      )}
      <div className="min-h-0 flex-1 overflow-auto">
        {list?.length === 0 && (
          <div className="max-w-[34rem] px-8 pt-[9vh]">
            <LayoutPanelLeft className="size-7 text-dim" strokeWidth={1.5} aria-hidden="true" />
            <h2 className="mt-5 font-medium text-[1.3125rem] tracking-[-0.01em]">
              Design the album
            </h2>
            <p className="mt-2 text-[0.9375rem] text-mist leading-relaxed">
              Choose the event, the print size and a style, then lay out the spreads. A project can
              hold several albums, such as the main book and two parent books.
            </p>
            <div className="mt-7">{newAlbum}</div>
          </div>
        )}
        {list && list.length > 0 && (
          <ul className="grid grid-cols-[repeat(auto-fill,minmax(15.5rem,1fr))] gap-5 px-8 pb-10">
            {list.map((album) => (
              <AlbumCard key={album.id} album={album} onDelete={() => setDoomed(album)} />
            ))}
          </ul>
        )}
      </div>
      <DeleteDialog album={doomed} onClose={() => setDoomed(null)} />
    </section>
  );
}

function AlbumCard({ album, onDelete }: { album: AlbumSummary; onDelete: () => void }) {
  const open = useAlbum((s) => s.open);
  const event = useAlbum((s) => s.catalog?.events.find((e) => e.id === album.event)?.name);
  return (
    <li className="group relative rounded-xl border border-line bg-panel hover:border-mist/35">
      <button
        type="button"
        onClick={() => void open(album.id)}
        className="block w-full rounded-xl p-4 text-left"
      >
        <div className="flex h-28 items-center justify-center rounded-lg bg-canvas/70">
          <SpreadShape
            aspect={spreadAspect(album.preset)}
            pages={album.preset.pagesPerSpread}
            height={spreadAspect(album.preset) > 2.6 ? 48 : 60}
          />
        </div>
        <h3 className="mt-3.5 truncate pr-14 font-medium text-[0.9375rem]">{album.name}</h3>
        <p className="mt-1 truncate text-dim text-xs">{event ?? "\u00a0"}</p>
        <p className="mt-2 text-mist text-xs">
          {album.preset.name}, {spreadsText(album.spreads)}
        </p>
        <p className="mt-0.5 text-dim text-xs">Changed {changedWhen(album.modifiedMs)}</p>
        {album.problem && (
          <p className="mt-2 text-ember text-xs">
            This album could not be read. Opening it restores its latest version.
          </p>
        )}
      </button>
      <button
        type="button"
        onClick={() => useReflow.getState().start(album)}
        aria-label={`Copy ${album.name} at another size`}
        title="Copy at another size"
        className="absolute top-5 right-12 rounded-md p-1.5 text-dim opacity-0 hover:bg-line/60 hover:text-ink focus-visible:opacity-100 group-hover:opacity-100"
      >
        <Copy className="size-4" aria-hidden="true" />
      </button>
      <button
        type="button"
        onClick={onDelete}
        aria-label={`Delete ${album.name}`}
        title="Delete album"
        className="absolute top-5 right-5 rounded-md p-1.5 text-dim opacity-0 hover:bg-line/60 hover:text-ink focus-visible:opacity-100 group-hover:opacity-100"
      >
        <Trash2 className="size-4" aria-hidden="true" />
      </button>
    </li>
  );
}

/** "just now", "5 minutes ago", "yesterday", "12 Dec 2026". */
function changedWhen(ms: number | null): string {
  const when = formatOpened(ms);
  return when === "Just now" ? "just now" : when;
}

function DeleteDialog({ album, onClose }: { album: AlbumSummary | null; onClose: () => void }) {
  const remove = useAlbum((s) => s.remove);
  return (
    <Dialog
      open={album !== null}
      onClose={onClose}
      title="Delete album"
      width="w-[min(28rem,92vw)]"
    >
      <div className="px-5 py-5 text-sm">
        <p className="text-ink">
          Delete “{album?.name}”? It leaves this list, along with its undo history.
        </p>
        <p className="mt-2 text-dim">A last copy stays inside the project folder.</p>
      </div>
      <footer className="flex justify-end gap-2 border-line border-t px-5 py-3.5">
        <button
          type="button"
          onClick={onClose}
          className="rounded-lg px-3.5 py-2 text-mist text-sm hover:bg-line/50 hover:text-ink"
        >
          Cancel
        </button>
        <button
          type="button"
          onClick={() => {
            if (album) void remove(album.id);
            onClose();
          }}
          className="rounded-lg bg-ember px-4 py-2 font-medium text-canvas text-sm hover:brightness-110"
        >
          Delete album
        </button>
      </footer>
    </Dialog>
  );
}
