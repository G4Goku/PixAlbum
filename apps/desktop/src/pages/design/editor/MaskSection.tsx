import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { num } from "@pixalbum/renderer";
import {
  brushOf,
  isFrame,
  MIN_FADE,
  SHAPES,
  shapeOf,
  softEdged,
  withBrush,
  withBrushSize,
  withMask,
} from "../../../lib/editor/mask";
import { changeSelected, previewSelected, savePreview } from "../../../store/style";
import { CHIP, FadeField } from "./FadeField";
import { PanelSection } from "./PanelSection";
import { PanelSlider } from "./PanelSlider";

/**
 * The selected photo frames' mask: their shape (a rectangle, an oval, a round-sided one, …), a fade
 * into the page, and a dry-brush edge. Shows the first frame's values.
 */
export function MaskSection({ chosen }: { chosen: readonly Element[] }) {
  const frames = chosen.filter(isFrame);
  const first = frames[0];
  if (!first) return null;
  const locked = frames.every((e) => e.locked);
  const shape = shapeOf(first);
  const brush = brushOf(first);
  const hidden = frames.some((e) => softEdged(e) && (e.shadow || num(e.border?.widthMm) > 0));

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
              void changeSelected(
                withMask({ shape: s.id }),
                s.id.startsWith("round")
                  ? `Rounded the frame’s ${s.id === "roundLeft" ? "left" : "right"} side`
                  : `Made the frame ${article(s.name)}`,
              )
            }
            className={CHIP}
          >
            {s.name}
          </button>
        ))}
      </div>
      <FadeField chosen={frames} locked={locked} what="photo" />
      <fieldset className="mt-3">
        <legend className="text-mist text-xs">Edge</legend>
        <div className="mt-1 grid grid-cols-3 gap-0.5">
          {[false, true].map((on) => (
            <button
              key={String(on)}
              type="button"
              disabled={locked}
              aria-pressed={!!brush === on}
              onClick={() =>
                void changeSelected(
                  withBrush(on),
                  on ? "Gave the photo a brush edge" : "Took the brush edge off",
                )
              }
              className={CHIP}
            >
              {on ? "Brush" : "None"}
            </button>
          ))}
        </div>
      </fieldset>
      {brush && (
        <PanelSlider
          label="Brush size"
          value={Math.round(num(brush.size) * 100)}
          min={MIN_FADE * 100}
          max={100}
          step={1}
          disabled={locked}
          format={(v) => `${v}%`}
          onPreview={(v) => previewSelected(withBrushSize(v / 100))}
          onCommit={() => void savePreview("Changed the brush edge's size")}
        />
      )}
      {hidden && (
        <p className="mt-2 text-dim text-xs">
          No border or shadow while the photo fades or has a brush edge.
        </p>
      )}
    </PanelSection>
  );
}

const article = (name: string) => `${/^[aeiou]/i.test(name) ? "an" : "a"} ${name.toLowerCase()}`;
