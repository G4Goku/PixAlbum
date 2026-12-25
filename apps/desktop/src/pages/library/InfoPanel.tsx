import { commands, type PhotoInfo_Serialize as PhotoInfo } from "@pixalbum/bindings";
import { useEffect, useState } from "react";
import { errorMessage, inApp } from "../../lib/app";
import { reasonWords } from "../../lib/cull";
import { FlagMark, Stars } from "./PhotoImage";

const cache = new Map<number, PhotoInfo>();

/** The loupe's side panel: file, capture time, camera and exposure of the focused photo. */
export function InfoPanel({ id }: { id: number }) {
  const [info, setInfo] = useState<PhotoInfo | null>(cache.get(id) ?? null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const known = cache.get(id);
    setInfo(known ?? null);
    setError(null);
    if (!inApp) return;
    let live = true;
    // Ask again even when cached: marks may have changed. Keep the cache small.
    commands
      .photoDetails(id)
      .then((fresh) => {
        if (cache.size > 500) cache.clear();
        cache.set(id, fresh);
        if (live) setInfo(fresh);
      })
      .catch((err: unknown) => live && setError(errorMessage(err)));
    return () => {
      live = false;
    };
  }, [id]);

  return (
    <aside
      aria-label="Photo details"
      className="w-64 shrink-0 overflow-y-auto border-line border-l bg-panel px-5 py-4 text-sm"
    >
      {error && <p className="text-ember">{error}</p>}
      {info && <Details info={info} />}
    </aside>
  );
}

function Details({ info }: { info: PhotoInfo }) {
  const rows: [string, string | null][] = [
    ["Taken", info.taken],
    ["Size", info.width > 0 ? `${info.width} × ${info.height}` : null],
    ["Camera", info.camera],
    ["Lens", info.lens],
    ["Shutter", info.shutter ? `${info.shutter} s` : null],
    ["Aperture", info.aperture ? `f/${trim(info.aperture)}` : null],
    ["ISO", info.iso ? String(info.iso) : null],
    ["Focal length", info.focal ? `${trim(info.focal)} mm` : null],
    ["Label", info.label ? capitalise(info.label) : null],
  ];
  return (
    <>
      <h2 className="break-all font-medium text-ink">{info.name}</h2>
      <p className="mt-0.5 break-all text-dim text-xs" title={info.folder}>
        {info.folder}
      </p>
      {info.missing && (
        <p className="mt-2 text-ember text-xs">The original file is not where it was imported.</p>
      )}
      <div className="mt-3 flex h-4 items-center gap-3">
        <Stars rating={info.rating} />
        <FlagMark flag={info.flag} />
      </div>
      <dl className="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-1.5">
        {rows
          .filter((r): r is [string, string] => r[1] !== null)
          .map(([term, value]) => (
            <div key={term} className="contents">
              <dt className="text-dim">{term}</dt>
              <dd className="min-w-0 break-words text-mist">{value}</dd>
            </div>
          ))}
      </dl>
      <Checks info={info} />
      {info.keywords.length > 0 && (
        <ul aria-label="Keywords" className="mt-4 flex flex-wrap gap-1.5">
          {info.keywords.map((k) => (
            <li key={k} className="rounded bg-raised px-2 py-0.5 text-mist text-xs">
              {k}
            </li>
          ))}
        </ul>
      )}
    </>
  );
}

/** What the photo checks found: the keep score, the issues in words, and the better shot of
 * its burst. Nothing until the photo is checked. */
function Checks({ info }: { info: PhotoInfo }) {
  if (info.score === null) return null;
  const reasons = reasonWords(info.issues).filter((r) => !r.startsWith("Extra"));
  return (
    <section aria-label="Checks" className="mt-4 border-line border-t pt-3">
      <p className="text-mist">
        Keep score <span className="text-ink tabular-nums">{info.score}</span>
        <span className="text-dim"> of 100</span>
      </p>
      {reasons.length > 0 && <p className="mt-1 text-ember text-xs">{reasons.join(" · ")}</p>}
      {info.best && (
        <p className="mt-1 break-all text-dim text-xs">
          Extra shot of a burst: {info.best} is better.
        </p>
      )}
    </section>
  );
}

/** 1.8 → "1.8", 50 → "50". */
function trim(n: number): string {
  return String(Math.round(n * 10) / 10);
}

function capitalise(s: string): string {
  return s.charAt(0).toUpperCase() + s.slice(1);
}
