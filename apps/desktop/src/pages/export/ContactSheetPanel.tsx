import type { AlbumView_Serialize as AlbumView } from "@pixalbum/bindings";
import { useEffect, useState } from "react";
import { JobProgress } from "../../components/JobProgress";
import { SheetChoices } from "../../components/SheetChoices";
import { useAlbum } from "../../store/album";
import { useContactSheet } from "../../store/contactSheet";
import { useJobs } from "../../store/jobs";
import { SpreadRange } from "./SpreadRange";

const check = "flex items-center gap-2 py-1.5 pl-[8.75rem] text-mist text-sm";

/** The album's spreads small on printable pages: which spreads, the paper, then the PDF. */
export function ContactSheetPanel({ album }: { album: AlbumView["album"] }) {
  const ours = useContactSheet((s) => s.albumId === album.id);
  const spreads = useContactSheet((s) => s.spreads);
  const cover = useContactSheet((s) => s.cover);
  const proof = useContactSheet((s) => s.proof);
  const started = useContactSheet((s) => s.albumJob);
  const error = useContactSheet((s) => s.albumError);
  const change = useContactSheet((s) => s.change);
  const make = useContactSheet((s) => s.makeOfAlbum);
  const show = useContactSheet((s) => s.show);
  const designSelection = useAlbum((s) => s.selection);
  const running = useJobs((s) =>
    s.jobs.some((j) => j.kind === "contact_sheet" && j.state === "running"),
  );
  const job = useJobs((s) => (started === null ? undefined : s.jobs.find((j) => j.id === started)));
  const [showError, setShowError] = useState<string | null>(null);

  useEffect(() => useContactSheet.getState().open(album.id), [album.id]);
  if (!ours) return null;

  const spreadIds = album.spreads.map((s) => s.id);
  const problem = error ?? showError;
  const start = () => {
    setShowError(null);
    void make(album);
  };

  return (
    <section aria-labelledby="contact-title" className="rounded-xl border border-line bg-panel p-4">
      <div className="flex items-baseline justify-between gap-4">
        <h2 id="contact-title" className="font-medium text-sm">
          Contact sheet
        </h2>
        <button
          type="button"
          onClick={start}
          disabled={running || spreadIds.length === 0}
          title={
            running
              ? "A contact sheet is being made."
              : spreadIds.length === 0
                ? "Add spreads to the album first."
                : undefined
          }
          className="rounded-lg border border-line px-3 py-1.5 text-ink text-sm hover:border-mist/45 disabled:opacity-40"
        >
          Make contact sheet
        </button>
      </div>
      <p className="mt-1 max-w-[34rem] text-dim text-xs leading-relaxed">
        The spreads small, with their numbers, in one PDF to print or send. It goes beside the
        album's exports.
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
        <SheetChoices />
        {album.cover && (
          <label className={check}>
            <input
              type="checkbox"
              checked={cover}
              onChange={(e) => change({ cover: e.target.checked })}
              className="size-4 accent-gold"
            />
            Start with the cover
          </label>
        )}
        <label className={check}>
          <input
            type="checkbox"
            checked={proof}
            onChange={(e) => change({ proof: e.target.checked })}
            className="size-4 accent-gold"
          />
          Mark each spread PROOF
        </label>
      </div>

      {job && (
        <JobProgress
          job={job}
          label="Contact sheet progress"
          showLabel="Show file"
          onShow={() => void show().then(setShowError)}
        />
      )}
      {problem && (
        <p role="alert" className="mt-3 text-ember text-xs">
          {problem}
        </p>
      )}
    </section>
  );
}
