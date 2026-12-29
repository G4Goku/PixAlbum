import type { Element_Serialize as Element, Preset_Serialize as Preset } from "@pixalbum/bindings";
import { spreadBox } from "@pixalbum/renderer";
import { onSpread, pinPoint } from "../../../lib/comments";
import type { View } from "../../../lib/editor/viewport";
import { useComments } from "../../../store/comments";
import { useEditor } from "../../../store/editor";
import { useLayouts } from "../../../store/layouts";
import { pickComment } from "./CommentsPanel";

/**
 * The client's pins on the open spread, numbered as in the Comments panel, only while that
 * panel shows (so they never sit over editing otherwise). A pin picks its comment; done ones
 * are dimmed, the picked one is ringed in gold.
 */
export function CommentPins({
  preset,
  view,
  elements,
}: {
  preset: Preset;
  view: View;
  elements: readonly Element[];
}) {
  const tab = useLayouts((s) => s.tab);
  const spread = useEditor((s) => s.spreadId);
  const comments = useComments((s) => s.comments);
  const selected = useComments((s) => s.selected);
  if (tab !== "comments" || spread === null) return null;
  // The proof's pages are the trimmed spread; a pin is a fraction of it.
  const trim = spreadBox(preset);
  // Drawn back to front, so open pins and the picked one sit on top.
  const pins = onSpread(comments, spread)
    .filter((c) => c.pin)
    .reverse()
    .sort((a, b) => Number(a.key === selected) - Number(b.key === selected));
  return (
    <div className="pointer-events-none absolute inset-0">
      {pins.map((c) => {
        const at = pinPoint(c.pin, view, trim, view.zoom);
        if (!at) return null;
        const picked = c.key === selected;
        return (
          <button
            key={c.key}
            type="button"
            title={c.text}
            aria-label={`Comment ${c.n}${c.done ? ", done" : ""}: ${c.text}`}
            aria-pressed={picked}
            onPointerDown={(e) => e.stopPropagation()}
            onPointerUp={(e) => e.stopPropagation()}
            onDoubleClick={(e) => e.stopPropagation()}
            onClick={() => pickComment(c, elements, preset)}
            className={`pointer-events-auto absolute flex size-6 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full bg-ink font-semibold text-[11px] text-canvas ${
              picked
                ? "shadow-[0_0_0_2px_var(--color-canvas),0_0_0_4px_var(--color-gold)]"
                : "shadow-[0_0_0_2px_var(--color-canvas)]"
            } ${c.done ? "opacity-45" : ""}`}
            style={{ left: at.left, top: at.top }}
          >
            {c.n}
          </button>
        );
      })}
    </div>
  );
}
