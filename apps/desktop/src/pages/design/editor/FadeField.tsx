import type { Element_Serialize as Element, FadeEdge } from "@pixalbum/bindings";
import { num } from "@pixalbum/renderer";
import { EDGES, fadeOf, MIN_FADE, withFadeEdge, withFadeSize } from "../../../lib/editor/mask";
import { changeSelected, previewSelected, savePreview } from "../../../store/style";
import { PanelSlider } from "./PanelSlider";

export const CHIP =
  "truncate rounded-md px-1 py-1 text-left text-mist text-xs hover:bg-raised hover:text-ink disabled:cursor-not-allowed disabled:opacity-40 aria-pressed:bg-raised aria-pressed:text-gold";

const WORDS: Record<FadeEdge, string> = {
  left: "from the left",
  right: "from the right",
  top: "from the top",
  bottom: "from the bottom",
  edges: "at its edges",
  sides: "at both sides",
  ends: "at the top and bottom",
};

/** The fade of photo frames or shapes: from which side, and how far. Shows the first one's. */
export function FadeField({
  chosen,
  locked,
  what,
}: {
  chosen: readonly Element[];
  locked: boolean;
  what: "photo" | "shape";
}) {
  const fade = chosen[0] ? fadeOf(chosen[0]) : null;
  return (
    <>
      <fieldset className="mt-3">
        <legend className="text-mist text-xs">Fade</legend>
        <div className="mt-1 grid grid-cols-3 gap-0.5">
          {[{ id: null, name: "None" }, ...EDGES].map((edge) => (
            <button
              key={edge.id ?? "none"}
              type="button"
              title={edge.id ? `Fades ${WORDS[edge.id]}` : undefined}
              disabled={locked}
              aria-pressed={(fade?.edge ?? null) === edge.id}
              onClick={() =>
                void changeSelected(
                  withFadeEdge(edge.id),
                  edge.id ? `Faded the ${what} ${WORDS[edge.id]}` : "Took the fade off",
                )
              }
              className={CHIP}
            >
              {edge.name}
            </button>
          ))}
        </div>
      </fieldset>
      {fade && (
        <PanelSlider
          label="Fade size"
          value={Math.round(num(fade.size) * 100)}
          min={MIN_FADE * 100}
          max={100}
          step={1}
          disabled={locked}
          format={(v) => `${v}%`}
          onPreview={(v) => previewSelected(withFadeSize(v / 100))}
          onCommit={() => void savePreview("Changed the fade size")}
        />
      )}
    </>
  );
}
