import { spreadsText } from "../../lib/album";
import { previewLines } from "../../lib/autoBuild";
import { useAutoBuild } from "../../store/autoBuild";

/** What the build would make: spreads and chapters, and what it leaves out. */
export function BuildPreview() {
  const preview = useAutoBuild((s) => s.preview);
  const problem = useAutoBuild((s) => s.problem);
  const previewing = useAutoBuild((s) => s.previewing);

  if (problem)
    return (
      <p role="alert" className="text-ember text-sm leading-snug">
        {problem}
      </p>
    );
  if (!preview) return <p className="text-dim text-sm">{previewing ? "Working it out…" : ""}</p>;

  const { headline, notes } = previewLines(preview);
  return (
    <div className={`flex flex-col gap-3 ${previewing ? "opacity-60" : ""}`} aria-live="polite">
      <p className="font-medium text-ink text-sm">{headline}</p>
      <ol className="flex flex-col gap-2">
        {preview.chapters.map((c, i) => (
          // Chapter names can repeat, so the index is part of the key.
          // biome-ignore lint/suspicious/noArrayIndexKey: chapters do not move.
          <li key={`${i}-${c.name}`} className="flex flex-col">
            <span className="truncate text-mist text-sm">{c.name}</span>
            <span className="text-dim text-xs tabular-nums">
              {spreadsText(c.spreads)}, {c.photos === 1 ? "1 photo" : `${c.photos} photos`}
            </span>
          </li>
        ))}
      </ol>
      {notes.map((n) => (
        <p key={n} className="text-dim text-xs leading-snug">
          {n}
        </p>
      ))}
    </div>
  );
}
