import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { num } from "@pixalbum/renderer";
import {
  EDGES,
  fadeOf,
  isFrame,
  MIN_FADE,
  SHAPES,
  shapeOf,
  withFadeEdge,
  withFadeSize,
  withMask,
} from "../../../lib/editor/mask";
import { changeSelected, previewSelected, savePreview } from "../../../store/style";
import { PanelSection } from "./PanelSection";
import { PanelSlider } from "./PanelSlider";

export const CHIP =
  "truncate rounded-md px-1 py-1 text-left text-mist text-xs hover:bg-raised hover:text-ink disabled:cursor-not-allowed disabled:opacity-40 aria-pressed:bg-raised aria-pressed:text-gold";

/**
 * The selected photo frames' mask: their shape (rectangle, oval, circle or arch) and a fade into
 * the page from one side or all edges. Shows the first frame's values.
 */
export function MaskSection({ chosen }: { chosen: readonly Element[] }) {
  const frames = chosen.filter(isFrame);
  const first = frames[0];
  if (!first) return null;
  const locked = frames.every((e) => e.locked);
  const shape = shapeOf(first);
  const fade = fadeOf(first);
  const shadowed = frames.some((e) => e.shadow && fadeOf(e));

  return (
    <PanelSection title="Shape">
      <div className="grid grid-cols-2 gap-0.5">
        {SHAPES.map((s) => (
          <button
            key={s.id}
            type="button"
            disabled={locked}
            aria-pressed={shape === s.id}
            onClick={() =>
              void changeSelected(withMask({ shape: s.id }), `Made the frame ${article(s.name)}`)
            }
            className={CHIP}
          >
            {s.name}
          </button>
        ))}
      </div>
      <fieldset className="mt-3">
        <legend className="text-mist text-xs">Fade</legend>
        <div className="mt-1 grid grid-cols-3 gap-0.5">
          {[{ id: null, name: "None" }, ...EDGES].map((edge) => (
            <button
              key={edge.id ?? "none"}
              type="button"
              disabled={locked}
              aria-pressed={(fade?.edge ?? null) === edge.id}
              onClick={() =>
                void changeSelected(
                  withFadeEdge(edge.id),
                  edge.id ? `Faded the photo ${fadeWords(edge.name)}` : "Took the fade off",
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
      {shadowed && <p className="mt-2 text-dim text-xs">No shadow while the photo fades.</p>}
    </PanelSection>
  );
}

const article = (name: string) =>
  name === "Rectangle"
    ? "a rectangle"
    : name === "Oval" || name === "Arch"
      ? `an ${name.toLowerCase()}`
      : `a ${name.toLowerCase()}`;

const fadeWords = (edge: string) =>
  edge === "Edges" ? "at its edges" : `from the ${edge.toLowerCase()}`;
