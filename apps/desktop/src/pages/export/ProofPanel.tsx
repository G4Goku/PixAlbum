import { useEffect } from "react";
import { nextRound, roundLine } from "../../lib/proofs";
import { useJobs } from "../../store/jobs";
import { useProofs } from "../../store/proofs";
import { useShare } from "../../store/share";
import { ProofComments } from "./ProofComments";
import { ShareCard } from "./ShareCard";

/**
 * Client proofs of the album: make the next one, follow it, and show the latest one's folder.
 * A proof is low-resolution pages marked PROOF in one page the client opens in a browser.
 */
export function ProofPanel({ albumId }: { albumId: string }) {
  const rounds = useProofs((s) => (s.albumId === albumId ? s.rounds : null));
  const studio = useProofs((s) => s.studio);
  const started = useProofs((s) => (s.albumId === albumId ? s.started : null));
  const error = useProofs((s) => (s.albumId === albumId ? s.error : null));
  const load = useProofs((s) => s.load);
  const make = useProofs((s) => s.make);
  const showFolder = useProofs((s) => s.showFolder);
  const running = useJobs((s) => s.jobs.find((j) => j.kind === "proof" && j.state === "running"));
  const job = useJobs((s) => (started ? s.jobs.find((j) => j.id === started.job) : undefined));
  const cancel = useJobs((s) => s.cancel);
  const shared = useShare((s) => (s.view?.album === albumId ? s.view : null));
  const sharing = useShare((s) => s.busy);
  const shareError = useShare((s) => s.error);
  const startShare = useShare((s) => s.start);
  const loadShare = useShare((s) => s.load);

  useEffect(() => {
    void load(albumId);
  }, [albumId, load]);
  // A new proof is shared in place of the last one: read which one the app serves.
  useEffect(() => {
    if (rounds) void loadShare();
  }, [rounds, loadShare]);

  const latest = rounds?.[0];
  const ours = job && job.id === running?.id;

  return (
    <section aria-labelledby="proof-title" className="rounded-xl border border-line bg-panel p-4">
      <div className="flex items-baseline justify-between gap-4">
        <h2 id="proof-title" className="font-medium text-sm">
          Client proof
        </h2>
        <button
          type="button"
          onClick={() => void make(albumId)}
          disabled={rounds === null || running !== undefined}
          title={running ? "A proof is being made." : undefined}
          className="rounded-lg border border-line px-3 py-1.5 text-ink text-sm hover:border-mist/45 disabled:opacity-40"
        >
          Make proof {nextRound(rounds)}
        </button>
      </div>
      <p className="mt-1 max-w-[34rem] text-dim text-xs leading-relaxed">
        Every spread, small and marked PROOF, in one page your client opens in any browser to
        comment and approve. It goes beside the album's exports, as a folder and a zip to send.
      </p>

      {ours && job ? (
        <div aria-live="polite" className="mt-4">
          <div className="flex items-baseline justify-between gap-4">
            <p className="text-sm">
              Drawing page {Math.min(job.done + 1, job.total)} of {job.total}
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
            aria-label="Proof progress"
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
        job &&
        job.state !== "done" && (
          <p
            aria-live="polite"
            className={`mt-4 text-sm ${job.state === "failed" ? "text-ember" : "text-mist"}`}
          >
            {job.message}
          </p>
        )
      )}

      {latest && (
        <div className="mt-4 flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-line border-t pt-3">
          <div className="min-w-0">
            <p className="text-sm">{roundLine(latest)}</p>
            <p className="mt-0.5 break-all text-dim text-xs">
              {latest.there ? latest.folder : "Its folder was moved or deleted."}
            </p>
          </div>
          {latest.there && (
            <div className="flex gap-2">
              <button
                type="button"
                onClick={() => void showFolder(latest.n)}
                className="rounded-lg border border-line px-3 py-1.5 text-ink text-sm hover:border-mist/45"
              >
                Show folder
              </button>
              {!shared && (
                <button
                  type="button"
                  onClick={() => void startShare(albumId)}
                  disabled={sharing}
                  title="Show the proof on phones and tablets on the studio's Wi-Fi"
                  className="rounded-lg border border-line px-3 py-1.5 text-ink text-sm hover:border-mist/45 disabled:opacity-40"
                >
                  Share on this network
                </button>
              )}
            </div>
          )}
        </div>
      )}
      {shared && <ShareCard view={shared} />}
      {shareError && (
        <p role="alert" className="mt-3 text-ember text-xs">
          {shareError}
        </p>
      )}

      {rounds !== null && rounds.length > 0 && <ProofComments albumId={albumId} />}

      {rounds !== null && !studio && (
        <p className="mt-3 text-dim text-xs">
          Add your studio name in Settings to put it on proofs.
        </p>
      )}
      {error && (
        <p role="alert" className="mt-3 text-ember text-xs">
          {error}
        </p>
      )}
    </section>
  );
}
