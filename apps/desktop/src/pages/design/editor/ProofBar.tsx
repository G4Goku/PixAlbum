import { X } from "lucide-react";
import { BUILTIN_NOTE, gamutText } from "../../../lib/proof";
import { shortcutKeys } from "../../../lib/shortcuts";
import { useProof } from "../../../store/proof";

/**
 * Under the editor's bar while proofing: the profile, how much of the spread it can't print,
 * the switches for the marks and the paper's white, and a way out.
 */
export function ProofBar({ cover }: { cover: boolean }) {
  const on = useProof((s) => s.on);
  const shown = useProof((s) => s.shown);
  const error = useProof((s) => s.error);
  const marks = useProof((s) => s.marks);
  const paper = useProof((s) => s.paper);
  const { toggle, setMarks, setPaper } = useProof.getState();
  if (!on) return null;
  const mod = shortcutKeys("Mod")[0];
  const what = error
    ? error
    : shown
      ? `Proof for ${shown.profile}. ${gamutText(shown.outOfGamut, cover)}`
      : "Drawing the proof…";

  return (
    <div
      role="status"
      className="flex items-center gap-5 border-line border-b bg-canvas px-4 py-1.5 text-sm"
    >
      <p className={`min-w-0 truncate ${error ? "text-ember" : "text-ink"}`} title={what}>
        {what}
        {shown?.builtin && !error && <span className="ml-2 text-dim">{BUILTIN_NOTE}</span>}
      </p>
      <div className="flex-1" />
      <label className="flex shrink-0 items-center gap-2 text-mist">
        <input
          type="checkbox"
          checked={marks}
          onChange={(e) => setMarks(e.target.checked)}
          className="size-4 accent-gold"
        />
        Mark colours it can't print
      </label>
      <label
        className="flex shrink-0 items-center gap-2 text-mist"
        title="Show the paper's white and the ink's black, as the print will look beside white paper"
      >
        <input
          type="checkbox"
          checked={paper}
          onChange={(e) => setPaper(e.target.checked)}
          className="size-4 accent-gold"
        />
        Simulate paper
      </label>
      <button
        type="button"
        onClick={toggle}
        title={`Stop proofing (${mod}+Shift+Y)`}
        aria-label="Stop proofing"
        className="rounded-lg p-1 text-mist hover:bg-raised hover:text-ink"
      >
        <X className="size-4" aria-hidden="true" />
      </button>
    </div>
  );
}
