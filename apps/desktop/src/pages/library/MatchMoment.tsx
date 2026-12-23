import {
  commands,
  type PhotoInfo_Serialize as PhotoInfo,
  type TimeShift,
} from "@pixalbum/bindings";
import { useEffect, useMemo, useState } from "react";
import { errorMessage, inApp } from "../../lib/app";
import { selectedInOrder } from "../../lib/selection";
import { formatShift } from "../../lib/timeShift";
import { usePhotos } from "../../store/photos";
import { PhotoImage } from "./PhotoImage";

interface Option {
  keep: PhotoInfo;
  plan: TimeShift;
}

/**
 * Line up two cameras from two selected photos of the same moment: one camera keeps its time,
 * the other is shifted so both photos get the same time.
 */
export function MatchMoment({ onApplied }: { onApplied: (message: string) => void }) {
  const list = usePhotos((s) => s.list);
  const selection = usePhotos((s) => s.selection);
  const pair = useMemo(() => (list ? selectedInOrder(selection, list.ids) : []), [list, selection]);
  const [a, b] = pair;
  const [options, setOptions] = useState<Option[] | null>(null);
  const [keep, setKeep] = useState(0);
  const [error, setError] = useState<string | null>(null);
  const [round, setRound] = useState(0);

  // biome-ignore lint/correctness/useExhaustiveDependencies: `round` reloads after a shift
  useEffect(() => {
    if (!inApp || a === undefined || b === undefined || pair.length !== 2) return;
    let stale = false;
    setError(null);
    Promise.all([
      commands.photoDetails(a),
      commands.photoDetails(b),
      commands.camerasMatch(a, b, false),
      commands.camerasMatch(b, a, false),
    ])
      .then(([infoA, infoB, keepA, keepB]) => {
        if (stale) return;
        const next = [
          { keep: infoA, plan: keepA },
          { keep: infoB, plan: keepB },
        ];
        setOptions(next);
        // Keep the camera that took more photos; shift the other.
        setKeep(keepA.photos <= keepB.photos ? 0 : 1);
      })
      .catch((err: unknown) => {
        if (!stale) {
          setOptions(null);
          setError(errorMessage(err));
        }
      });
    return () => {
      stale = true;
    };
  }, [a, b, pair.length, round]);

  if (pair.length !== 2 || a === undefined || b === undefined) {
    return (
      <section className="rounded-lg border border-line px-4 py-3">
        <h3 className="font-medium text-sm">Line up two cameras</h3>
        <p className="mt-1 text-dim text-xs">
          Select two photos of the same moment, one from each camera (Ctrl+click in the grid), for
          example the ring exchange, then open Camera times again.
        </p>
      </section>
    );
  }

  const chosen = options?.[keep];
  const apply = () => {
    if (!chosen) return;
    const shifted = keep === 0 ? b : a;
    commands
      .camerasMatch(chosen.keep.id, shifted, true)
      .then((plan) => {
        const n = plan.photos === 1 ? "1 photo" : `${plan.photos} photos`;
        onApplied(`Shifted ${plan.camera} by ${formatShift(plan.changeS)} (${n})`);
        setRound((r) => r + 1);
      })
      .catch((err: unknown) => setError(errorMessage(err)));
  };

  return (
    <section className="rounded-lg border border-line px-4 py-3">
      <h3 className="font-medium text-sm">Line up two cameras</h3>
      {error && <p className="mt-1 text-ember text-xs">{error}</p>}
      {options && (
        <fieldset className="mt-3">
          <legend className="text-dim text-xs">Keep the time of</legend>
          <div className="mt-2 grid grid-cols-2 gap-3">
            {options.map((o, i) => (
              <Choice
                key={o.keep.id}
                info={o.keep}
                checked={keep === i}
                onChange={() => setKeep(i)}
              />
            ))}
          </div>
        </fieldset>
      )}
      {chosen && (
        <div className="mt-3 flex items-center justify-between gap-3">
          <p className="text-mist text-sm">
            {chosen.plan.changeS === 0
              ? "These two cameras already agree."
              : `${chosen.plan.camera} moves by ${formatShift(chosen.plan.changeS)}.`}
          </p>
          <button
            type="button"
            onClick={apply}
            disabled={chosen.plan.changeS === 0}
            className="shrink-0 rounded-lg bg-gold px-3.5 py-1.5 font-medium text-canvas text-sm hover:bg-sunbeam disabled:opacity-45"
          >
            Shift {chosen.plan.camera}
          </button>
        </div>
      )}
    </section>
  );
}

function Choice({
  info,
  checked,
  onChange,
}: {
  info: PhotoInfo;
  checked: boolean;
  onChange: () => void;
}) {
  const state = usePhotos((s) => {
    const i = s.index.get(info.id);
    return i === undefined ? 0 : (s.list?.state[i] ?? 0);
  });
  return (
    <label
      className={`flex cursor-default items-center gap-3 rounded-lg border p-2 ${
        checked ? "border-gold bg-line/40" : "border-line"
      }`}
    >
      <input type="radio" name="keep" checked={checked} onChange={onChange} className="sr-only" />
      <span className="size-14 shrink-0 overflow-hidden rounded bg-canvas">
        <PhotoImage id={info.id} state={state} image="t" className="size-full object-cover" />
      </span>
      <span className="min-w-0 text-xs">
        <span className="block truncate text-ink">{info.camera ?? "Unknown camera"}</span>
        <span className="block truncate text-dim">{info.name}</span>
        <span className="block text-mist tabular-nums">{info.taken ?? "No capture time"}</span>
      </span>
    </label>
  );
}
