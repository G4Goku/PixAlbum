import type {
  Element_Serialize as Element,
  Preset_Serialize as Preset,
  Spread_Serialize as Spread,
} from "@pixalbum/bindings";
import { spreadBox } from "@pixalbum/renderer";
import { frameUnder, type Numbered, onSpread, stateLine } from "../../../lib/comments";
import { useAlbum } from "../../../store/album";
import { nextComment, useComments } from "../../../store/comments";
import { useElements } from "../../../store/elements";
import { CompareDialog, compareWidth } from "./CompareDialog";

const BUTTON =
  "rounded-lg border border-line px-2.5 py-1 text-ink text-xs hover:border-mist/45 disabled:opacity-40";

/** Picks a comment, and the photo frame under its pin when there is one. */
export function pickComment(c: Numbered, elements: readonly Element[], preset: Preset): void {
  useComments.getState().select(c.key);
  const frame = frameUnder(elements, c.pin, spreadBox(preset));
  if (frame) useElements.getState().select([frame.id]);
}

/**
 * The client's side of the open spread: where they stand on it (with the spread then and now),
 * then their comments, numbered as their pins on the canvas, open ones first, each marked done
 * once dealt with. Below them: how many are open elsewhere and Next, and the album's approval.
 */
export function CommentsPanel({
  preset,
  spread,
  elements,
  cover,
}: {
  preset: Preset;
  spread: Spread | undefined;
  elements: readonly Element[];
  /** The open spread is the cover. */
  cover: boolean;
}) {
  const albumId = useAlbum((s) => s.view?.album.id ?? null);
  const files = useComments((s) => s.files);
  const comments = useComments((s) => s.comments);
  const counts = useComments((s) => s.counts);
  const selected = useComments((s) => s.selected);
  const busy = useComments((s) => s.busy);
  const error = useComments((s) => s.error);
  const note = useComments((s) => s.note);
  const importFile = useComments((s) => s.importFile);
  const setDone = useComments((s) => s.setDone);
  const page = useComments((s) => (spread ? s.pages.get(spread.id) : undefined));
  const proofed = useComments((s) => [...s.pages.values()].some((p) => p.proofed > 0));
  const approval = useComments((s) => s.album);
  const openCompare = useComments((s) => s.openCompare);

  const here = spread ? onSpread(comments, spread.id) : [];
  const open = here.filter((c) => !c.done);
  const done = here.filter((c) => c.done);
  const elsewhere = [...counts].reduce((n, [id, k]) => (id === spread?.id ? n : n + k), 0);
  const gone = comments.filter((c) => c.spread === 0 && !c.done);

  const row = (c: Numbered) => (
    <li key={c.key}>
      <div
        className={`rounded-lg border px-3 py-2 ${
          c.key === selected ? "border-gold" : "border-line"
        } ${c.done ? "opacity-55" : ""}`}
      >
        <button
          type="button"
          onClick={() => pickComment(c, elements, preset)}
          aria-pressed={c.key === selected}
          className="flex w-full gap-2 text-left"
        >
          <span
            aria-hidden="true"
            className={`mt-px flex size-5 shrink-0 items-center justify-center rounded-full font-medium text-[10px] ${
              c.pin ? "bg-ink text-canvas" : "border border-line text-mist"
            }`}
          >
            {c.n}
          </span>
          <span className="min-w-0 whitespace-pre-wrap break-words text-sm">{c.text}</span>
        </button>
        <div className="mt-1.5 flex items-center justify-between gap-2 pl-7">
          <span className="min-w-0 text-dim text-xs">
            {c.client}, proof {c.round}
            {c.pin ? "" : ", no pin"}
          </span>
          <button type="button" onClick={() => void setDone(c.key, !c.done)} className={BUTTON}>
            {c.done ? "Open again" : "Done"}
          </button>
        </div>
      </div>
    </li>
  );

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-4">
      {proofed && spread && (
        <div className="flex flex-col items-start gap-2">
          <p className={`text-xs ${page?.state === "changes" ? "text-ember" : "text-mist"}`}>
            {stateLine(page, cover)}
          </p>
          {page && page.proofed > 0 && (
            <button
              type="button"
              onClick={() => void openCompare(spread.id, compareWidth())}
              className={BUTTON}
            >
              Compare with proof {page.proofed}
            </button>
          )}
          <CompareDialog name={cover ? "The cover" : "This spread"} />
        </div>
      )}
      {files.length === 0 ? (
        <p className="text-mist text-sm leading-relaxed">
          No client comments yet. When a client saves comments from a proof, import their file here
          to see each one on its spread.
        </p>
      ) : here.length === 0 ? (
        <p className="text-mist text-sm">No comments on this spread.</p>
      ) : (
        <>
          <ul aria-label="Comments on this spread" className="flex flex-col gap-2">
            {open.map(row)}
          </ul>
          {done.length > 0 && (
            <details>
              <summary className="cursor-default text-dim text-xs hover:text-mist">
                {done.length} done
              </summary>
              <ul className="mt-2 flex flex-col gap-2">{done.map(row)}</ul>
            </details>
          )}
        </>
      )}

      {elsewhere > 0 && (
        <div className="flex items-center justify-between gap-2">
          <span className="text-mist text-xs">{elsewhere} open on other spreads</span>
          <button type="button" onClick={() => nextComment()} className={BUTTON}>
            Next
          </button>
        </div>
      )}
      {gone.length > 0 && (
        <details>
          <summary className="cursor-default text-dim text-xs hover:text-mist">
            {gone.length} on spreads no longer in the album
          </summary>
          <ul className="mt-2 flex flex-col gap-2">{gone.map(row)}</ul>
        </details>
      )}

      <div className="mt-auto flex flex-col gap-2 border-line border-t pt-3">
        {approval && (
          <p className="text-gold text-xs">
            {approval.client} approved the album on proof {approval.round}
            {approval.changed ? "; it changed since." : "."}
          </p>
        )}
        <button
          type="button"
          onClick={() => albumId && void importFile(albumId)}
          disabled={!albumId || busy}
          className={`${BUTTON} self-start`}
        >
          Import comments…
        </button>
        {note && <p className="text-dim text-xs">{note}</p>}
        {error && (
          <p role="alert" className="text-ember text-xs">
            {error}
          </p>
        )}
      </div>
    </div>
  );
}
