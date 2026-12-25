import { useId } from "react";
import { actionLabel, bestByScore, bucketById } from "../../lib/cull";
import { buildFilter } from "../../lib/filter";
import { useCull } from "../../store/cull";
import { usePhotos } from "../../store/photos";

/** The open bucket's one action, for exactly the photos shown: reject them all, or pick the
 * best-scored N of them. One undo step either way. */
export function CullActions() {
  const bucket = useCull((s) => bucketById(s.bucket));
  const pickCount = useCull((s) => s.pickCount);
  const list = usePhotos((s) => s.list);
  const narrowed = usePhotos((s) => buildFilter(s.chips, s.typed) !== "");
  const countId = useId();
  // An empty bucket says so in the grid; a button for nothing would only be noise.
  if (!bucket.action || !list || list.ids.length === 0) return null;

  const shown = list.ids.length;
  const n = bucket.action === "reject" ? shown : bestByScore(list, pickCount).length;
  return (
    <div className="flex items-center gap-3 px-8 pt-3">
      {bucket.action === "pick" && (
        <>
          <label htmlFor={countId} className="text-mist text-sm">
            How many
          </label>
          <input
            id={countId}
            type="number"
            min={1}
            value={pickCount}
            onChange={(e) => useCull.getState().setPickCount(Number(e.target.value))}
            className="w-20 rounded-md border border-line bg-panel px-2 py-1 text-ink text-sm tabular-nums"
          />
        </>
      )}
      <button
        type="button"
        disabled={n === 0}
        onClick={() =>
          void (bucket.action === "reject"
            ? useCull.getState().rejectListed()
            : useCull.getState().pickBest())
        }
        className="rounded-lg bg-gold px-3.5 py-1.5 font-medium text-canvas text-sm enabled:hover:bg-sunbeam disabled:opacity-45"
      >
        {actionLabel(bucket.action, n)}
      </button>
      <span className="text-dim text-xs">
        {narrowed
          ? "Only the photos the filter shows."
          : bucket.action === "pick"
            ? "Highest keep scores first."
            : "Look them over first: open one with Space."}
      </span>
    </div>
  );
}
