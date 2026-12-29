import { Dialog } from "../../../components/Dialog";
import { compareUrl } from "../../../lib/pxa";
import { useComments } from "../../../store/comments";

/** The width to draw each side at: about half the window, in device pixels. */
export function compareWidth(): number {
  return Math.min(1600, Math.round(window.innerWidth * 0.46 * (window.devicePixelRatio || 1)));
}

function madeOn(atMs: number | null): string {
  if (!atMs) return "";
  return new Date(atMs).toLocaleDateString(undefined, { day: "numeric", month: "short" });
}

/**
 * A spread as the client saw it in the latest proof that showed it, beside the spread now:
 * both trimmed and without proof marks, drawn by the app from the preview cache.
 */
export function CompareDialog({ name }: { name: string }) {
  const compare = useComments((s) => s.compare);
  const close = useComments((s) => s.closeCompare);
  const view = compare?.view;
  const sides = view
    ? [
        {
          label: `Proof ${view.round}${madeOn(view.atMs) ? `, ${madeOn(view.atMs)}` : ""}`,
          token: view.then,
        },
        { label: "Now", token: view.now },
      ]
    : [];
  return (
    <Dialog
      open={compare !== null}
      onClose={close}
      title={`${name}: then and now`}
      width="w-[min(96rem,96vw)]"
    >
      <div className="p-5">
        {compare?.error ? (
          <p role="alert" className="text-ember text-sm">
            {compare.error}
          </p>
        ) : !view ? (
          <p className="text-mist text-sm" aria-live="polite">
            Drawing the spread as the client saw it…
          </p>
        ) : (
          <div className="grid gap-4 md:grid-cols-2">
            {sides.map((side) => (
              <figure key={side.token} className="m-0 flex flex-col gap-2">
                <img
                  src={compareUrl(side.token)}
                  alt={`${name}, ${side.label}`}
                  width={view.width}
                  height={view.height}
                  className="h-auto w-full bg-white shadow-[0_0_0_1px_var(--color-line)]"
                />
                <figcaption className="text-mist text-xs">{side.label}</figcaption>
              </figure>
            ))}
          </div>
        )}
      </div>
    </Dialog>
  );
}
