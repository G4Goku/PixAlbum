import {
  type Album_Serialize as Album,
  type AlbumView_Serialize as AlbumView,
  events,
  type Spread_Serialize as Spread,
  type SpreadState,
} from "@pixalbum/bindings";
import { spreadBox } from "@pixalbum/renderer";
import type { CanvasKit } from "canvaskit-wasm";
import { Check, Plus } from "lucide-react";
import { Fragment, useEffect, useMemo, useRef, useState } from "react";
import { inApp } from "../../../lib/app";
import { stripMark } from "../../../lib/comments";
import { coverAlbum } from "../../../lib/cover";
import { Thumbs } from "../../../lib/editor/thumbs";
import { useAlbum } from "../../../store/album";
import { useComments } from "../../../store/comments";
import { useEditor } from "../../../store/editor";
import { useFonts } from "../../../store/fonts";
import { useShownPanels } from "../../../store/panels";
import { useSpreadDrag } from "../useSpreadDrag";

/** Thumbnail height in CSS pixels. */
const THUMB_H = 56;
/** Time each frame may spend drawing thumbnails, in milliseconds. */
const FRAME_BUDGET = 8;

/** Thumbnails waiting to be drawn, a few each frame; the latest request per spread wins. */
class ThumbQueue {
  private readonly jobs = new Map<number, () => void>();
  private frame = 0;

  add(id: number, job: () => void): void {
    this.jobs.delete(id);
    this.jobs.set(id, job);
    if (!this.frame) this.frame = requestAnimationFrame(this.run);
  }

  remove(id: number): void {
    this.jobs.delete(id);
  }

  dispose(): void {
    cancelAnimationFrame(this.frame);
    this.frame = 0;
    this.jobs.clear();
  }

  private readonly run = () => {
    this.frame = 0;
    const start = performance.now();
    for (const [id, job] of this.jobs) {
      this.jobs.delete(id);
      job();
      if (performance.now() - start > FRAME_BUDGET) break;
    }
    if (this.jobs.size > 0) this.frame = requestAnimationFrame(this.run);
  };
}

/**
 * Every spread along the bottom of the editor, drawn by the same renderer as the canvas: click
 * to open one, drag to reorder, add one after the open spread. The cover, if any, comes first
 * and stays there.
 */
export function SpreadStrip({
  ck,
  view,
  spreadId,
}: {
  ck: CanvasKit;
  view: AlbumView;
  spreadId: number;
}) {
  const drop = useAlbum((s) => s.drop);
  const openSpread = useEditor((s) => s.openSpread);
  const counts = useComments((s) => s.counts);
  const states = useComments((s) => s.pages);
  const about = (name: string, id: number) =>
    withComments(name, counts.get(id), states.get(id)?.state);
  const { album } = view;
  const shown = useShownPanels().strip;
  const order = album.spreads.map((s) => s.id);
  const box = spreadBox(album.preset);
  const width = Math.round((box.w / box.h) * THUMB_H);
  const cover = coverAlbum(view);
  const coverSpread = cover?.spreads[0];
  const coverBox = cover ? spreadBox(cover.preset) : null;
  const dpr = window.devicePixelRatio || 1;
  // Made in the effect, so a remount (React's dev check included) never keeps disposed ones.
  const [tools, setTools] = useState<{ thumbs: Thumbs; queue: ThumbQueue } | null>(null);
  const [fresh, setFresh] = useState(0);
  const { drag, pressSpread, area, takeDragged } = useSpreadDrag(
    order,
    [spreadId],
    () => {},
    (ids, gap) => void drop(ids, gap),
  );

  useEffect(() => {
    const thumbs = new Thumbs(ck);
    const queue = new ThumbQueue();
    setTools({ thumbs, queue });
    const unlisten = inApp
      ? events.previewsReadyEvent.listen((e) => {
          if (thumbs.refresh(e.payload.ids)) setFresh((n) => n + 1);
        })
      : null;
    return () => {
      void unlisten?.then((stop) => stop());
      queue.dispose();
      thumbs.dispose();
      setTools(null);
    };
  }, [ck]);

  useEffect(() => {
    if (!shown) return;
    document
      .querySelector(`[data-spread-id="${spreadId}"]`)
      ?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }, [spreadId, shown]);

  const add = async () => {
    const a = useAlbum.getState();
    await a.addSpread();
    const added = useAlbum.getState().cursor;
    if (added !== null && added !== spreadId) openSpread(added);
  };

  const mark = (
    <div
      aria-hidden="true"
      className="-mx-[7px] w-[2px] shrink-0 self-start rounded-full bg-gold"
      style={{ height: THUMB_H + 6 }}
    />
  );

  return (
    <div
      role="listbox"
      aria-label="Spreads"
      data-scroll="x"
      className={`flex h-[100px] shrink-0 items-start gap-3 overflow-x-auto overflow-y-hidden border-line border-t bg-canvas px-4 pt-3 ${
        drag ? "cursor-grabbing" : ""
      }`}
      {...area}
    >
      {cover && coverSpread && coverBox && (
        <button
          type="button"
          role="option"
          aria-selected={coverSpread.id === spreadId}
          aria-label={about("Cover", coverSpread.id)}
          tabIndex={-1}
          data-spread-id={coverSpread.id}
          onClick={() => openSpread(coverSpread.id)}
          className="group flex shrink-0 select-none flex-col items-center gap-1 outline-none"
        >
          <div
            className={`rounded-[3px] p-[3px] ${
              coverSpread.id === spreadId
                ? "shadow-[0_0_0_2px_var(--color-gold)]"
                : "group-hover:shadow-[0_0_0_1px_var(--color-line)]"
            }`}
          >
            {tools ? (
              <StripThumb
                album={cover}
                index={0}
                spread={coverSpread}
                thumbs={tools.thumbs}
                queue={tools.queue}
                width={Math.round((coverBox.w / coverBox.h) * THUMB_H)}
                dpr={dpr}
                fresh={fresh}
              />
            ) : (
              <div className="bg-white" style={{ width, height: THUMB_H }} />
            )}
          </div>
          <span
            className={`flex items-center gap-1 text-[11px] ${coverSpread.id === spreadId ? "text-ink" : "text-dim"}`}
          >
            <StateMark state={states.get(coverSpread.id)?.state} />
            Cover
            <CommentCount n={counts.get(coverSpread.id)} />
          </span>
        </button>
      )}
      {album.spreads.map((spread, i) => {
        const open = spread.id === spreadId;
        return (
          <Fragment key={spread.id}>
            {drag?.gap === i && mark}
            {/* biome-ignore lint/a11y/useKeyWithClickEvents: PageUp and PageDown move between spreads (useEditorKeys) */}
            <div
              role="option"
              aria-selected={open}
              aria-label={about(`Spread ${i + 1}`, spread.id)}
              tabIndex={-1}
              data-spread-index={i}
              data-spread-id={spread.id}
              onPointerDown={(e) => pressSpread(e, spread.id)}
              onClick={() => {
                if (!takeDragged()) openSpread(spread.id);
              }}
              className={`group flex shrink-0 select-none flex-col items-center gap-1 outline-none ${
                drag?.ids.includes(spread.id) ? "opacity-40" : ""
              }`}
            >
              <div
                className={`rounded-[3px] p-[3px] ${
                  open
                    ? "shadow-[0_0_0_2px_var(--color-gold)]"
                    : "group-hover:shadow-[0_0_0_1px_var(--color-line)]"
                }`}
              >
                {tools ? (
                  <StripThumb
                    album={album}
                    index={i}
                    spread={spread}
                    thumbs={tools.thumbs}
                    queue={tools.queue}
                    width={width}
                    dpr={dpr}
                    fresh={fresh}
                  />
                ) : (
                  <div className="bg-white" style={{ width, height: THUMB_H }} />
                )}
              </div>
              <span
                className={`flex items-center gap-1 text-[11px] tabular-nums ${open ? "text-ink" : "text-dim"}`}
              >
                <StateMark state={states.get(spread.id)?.state} />
                {i + 1}
                <CommentCount n={counts.get(spread.id)} />
              </span>
            </div>
          </Fragment>
        );
      })}
      {drag?.gap === album.spreads.length && mark}
      <button
        type="button"
        data-spread-end=""
        title="Add a spread after this one"
        aria-label="Add spread"
        onClick={() => void add()}
        className="flex shrink-0 items-center justify-center rounded-[3px] border border-line border-dashed text-dim hover:border-mist/60 hover:text-mist"
        style={{ width: Math.min(width, THUMB_H) + 6, height: THUMB_H + 6 }}
      >
        <Plus className="size-5" strokeWidth={1.5} aria-hidden="true" />
      </button>
    </div>
  );
}

/** One spread's thumbnail, drawn again only when that spread (or the album size) changes. */
function withComments(name: string, n: number | undefined, state?: SpreadState): string {
  const mark = stripMark(state);
  const parts = [name];
  if (mark) parts.push(mark.label);
  if (n) parts.push(`${n} open client comment${n === 1 ? "" : "s"}`);
  return parts.join(", ");
}

/** Where the client stands on a spread: a check, a dot for changes, a ring once changed. */
function StateMark({ state }: { state: SpreadState | undefined }) {
  const mark = stripMark(state);
  if (!mark) return null;
  const title = `Client: ${mark.label}`;
  if (mark.kind === "approved") {
    return (
      <span aria-hidden="true" title={title} className="text-gold">
        <Check className="size-3" strokeWidth={2.5} />
      </span>
    );
  }
  return (
    <span
      aria-hidden="true"
      title={title}
      className={`size-2 rounded-full ${
        mark.kind === "changes" ? "bg-ember" : "border border-mist bg-transparent"
      }`}
    />
  );
}

/** The open client comments on a spread, beside its number. */
function CommentCount({ n }: { n: number | undefined }) {
  if (!n) return null;
  return (
    <span
      aria-hidden="true"
      title={`${n} open client comment${n === 1 ? "" : "s"}`}
      className="min-w-4 rounded-full bg-gold px-1 text-center font-medium text-[10px] text-canvas leading-4"
    >
      {n}
    </span>
  );
}

function StripThumb({
  album,
  index,
  spread,
  thumbs,
  queue,
  width,
  dpr,
  fresh,
}: {
  album: Album;
  index: number;
  spread: Spread;
  thumbs: Thumbs;
  queue: ThumbQueue;
  width: number;
  dpr: number;
  /** Bumped when better photos arrived. */
  fresh: number;
}) {
  const ref = useRef<HTMLCanvasElement>(null);
  const latest = useRef({ album, index });
  latest.current = { album, index };
  const content = useMemo(
    () => JSON.stringify(spread) + JSON.stringify(album.preset),
    [spread, album.preset],
  );
  const id = spread.id;

  const fonts = useFonts((s) => s.version);

  // biome-ignore lint/correctness/useExhaustiveDependencies: `content`, `fresh` and `fonts` say when to draw again
  useEffect(() => {
    let live = true;
    const job = () => {
      const canvas = ref.current;
      if (!live || !canvas) return;
      const { album, index } = latest.current;
      const wait = thumbs.draw(album, index, canvas, Math.round(THUMB_H * dpr));
      void wait?.then(() => {
        if (live) queue.add(id, job);
      });
    };
    queue.add(id, job);
    return () => {
      live = false;
      queue.remove(id);
    };
  }, [content, fresh, fonts, dpr, id, thumbs, queue]);

  return <canvas ref={ref} className="block bg-white" style={{ width, height: THUMB_H }} />;
}
