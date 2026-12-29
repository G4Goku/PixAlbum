import type { AlbumView_Serialize as AlbumView, Band } from "@pixalbum/bindings";
import { useEffect } from "react";
import { Choice } from "../../components/Choice";
import { carouselSpreads, countLine } from "../../lib/carousel";
import { useAlbum } from "../../store/album";
import { useCarousel } from "../../store/carousel";
import { useJobs } from "../../store/jobs";
import { SpreadRange } from "./SpreadRange";

const BANDS: { value: Band; label: string }[] = [
  { value: "white", label: "White" },
  { value: "warm", label: "Warm white" },
  { value: "charcoal", label: "Charcoal" },
];
const button =
  "rounded-lg border border-line px-3 py-1.5 text-ink text-sm hover:border-mist/45 disabled:opacity-40";

/** The album as slides for a post: which spreads, the cover first, the bands, then the folder. */
export function CarouselPanel({ album }: { album: AlbumView["album"] }) {
  const ours = useCarousel((s) => s.albumId === album.id);
  const spreads = useCarousel((s) => s.spreads);
  const cover = useCarousel((s) => s.cover);
  const band = useCarousel((s) => s.band);
  const started = useCarousel((s) => s.job);
  const error = useCarousel((s) => s.error);
  const change = useCarousel((s) => s.change);
  const make = useCarousel((s) => s.make);
  const showFolder = useCarousel((s) => s.showFolder);
  const designSelection = useAlbum((s) => s.selection);
  const running = useJobs((s) =>
    s.jobs.some((j) => j.kind === "carousel" && j.state === "running"),
  );
  const job = useJobs((s) => (started === null ? undefined : s.jobs.find((j) => j.id === started)));
  const cancel = useJobs((s) => s.cancel);

  useEffect(() => useCarousel.getState().open(album.id), [album.id]);
  if (!ours) return null;

  const spreadIds = album.spreads.map((s) => s.id);
  const count = carouselSpreads(spreads, spreadIds).length;
  const withCover = cover && Boolean(album.cover);

  return (
    <section
      aria-labelledby="carousel-title"
      className="rounded-xl border border-line bg-panel p-4"
    >
      <div className="flex items-baseline justify-between gap-4">
        <h2 id="carousel-title" className="font-medium text-sm">
          Social carousel
        </h2>
        <button
          type="button"
          onClick={() => void make(album)}
          disabled={running || count === 0}
          title={
            running
              ? "A carousel is being made."
              : count === 0
                ? "Add spreads to the album first."
                : undefined
          }
          className={button}
        >
          Make carousel
        </button>
      </div>
      <p className="mt-1 max-w-[34rem] text-dim text-xs leading-relaxed">
        Each spread across two 4:5 slides (1080 × 1350) that swipe as one picture. The studio name
        from Settings, if there is one, goes small on the last slide.
      </p>

      <div className="mt-3 max-w-[25rem]">
        <SpreadRange
          key={spreadIds.join(",")}
          label="Spreads"
          chosen={spreads}
          spreadIds={spreadIds}
          designSelection={designSelection}
          onChange={(ids) => change({ spreads: ids })}
        />
        <Choice
          label="Bands"
          value={band}
          options={BANDS}
          onChange={(value) => change({ band: value })}
        />
        {album.cover && (
          <label className="flex items-center gap-2 py-1.5 pl-[8.75rem] text-mist text-sm">
            <input
              type="checkbox"
              checked={cover}
              onChange={(e) => change({ cover: e.target.checked })}
              className="size-4 accent-gold"
            />
            Start with the front cover
          </label>
        )}
        {count > 0 && (
          <p className="pt-1 pl-[8.75rem] text-dim text-xs">{countLine(count, withCover)}</p>
        )}
      </div>

      {job?.state === "running" ? (
        <div aria-live="polite" className="mt-4">
          <div className="flex items-baseline justify-between gap-4">
            <p className="text-sm">
              Drawing {Math.min(job.done + 1, job.total)} of {job.total}
            </p>
            <button
              type="button"
              onClick={() => void cancel(job.id)}
              className="text-mist text-sm hover:text-ink"
            >
              Stop
            </button>
          </div>
          <div
            role="progressbar"
            aria-label="Carousel progress"
            aria-valuemin={0}
            aria-valuemax={job.total}
            aria-valuenow={job.done}
            className="mt-3 h-1 overflow-hidden rounded-full bg-raised"
          >
            <div
              className="h-full bg-gold transition-[width]"
              style={{ width: `${job.total ? (job.done / job.total) * 100 : 0}%` }}
            />
          </div>
        </div>
      ) : (
        job && (
          <div
            aria-live="polite"
            className="mt-4 flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-line border-t pt-3"
          >
            <p className={`text-sm ${job.state === "failed" ? "text-ember" : "text-mist"}`}>
              {job.message}
            </p>
            {job.state === "done" && (
              <button type="button" onClick={() => void showFolder()} className={button}>
                Show folder
              </button>
            )}
          </div>
        )
      )}
      {error && (
        <p role="alert" className="mt-3 text-ember text-xs">
          {error}
        </p>
      )}
    </section>
  );
}
