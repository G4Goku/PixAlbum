import type { Element_Serialize as Element, Shadow, Unit } from "@pixalbum/bindings";
import { num } from "@pixalbum/renderer";
import { lengthText } from "../../../lib/album";
import { softEdged } from "../../../lib/editor/mask";
import { changeSelected, previewSelected, savePreview } from "../../../store/style";
import { ColorField } from "./ColorField";
import { PanelCheck } from "./PanelCheck";
import { PanelSection } from "./PanelSection";
import { PanelSlider } from "./PanelSlider";

/** A soft shadow down and to the right, as a new shadow starts. */
const NEW_SHADOW: Shadow = { dxMm: 1, dyMm: 1.5, blurMm: 3, color: "#000000", opacity: 0.35 };

/** Slider ranges in millimetres. */
const MAX_OFFSET = 20;
const MAX_BLUR = 20;

const withShadow = (patch: Partial<Shadow>) => (e: Element) =>
  e.shadow ? { ...e, shadow: { ...e.shadow, ...patch } } : e;

/**
 * The selection's drop shadow: on or off, its colour, how far across and down it falls, how
 * soft and how strong it is. Shows the first element's values.
 */
export function ShadowSection({
  chosen,
  swatches,
  unit,
}: {
  chosen: readonly Element[];
  swatches: readonly string[];
  unit: Unit;
}) {
  const first = chosen[0];
  if (!first) return null;
  const locked = chosen.every((e) => e.locked);
  const shadow = chosen.find((e) => e.shadow)?.shadow ?? null;
  const hidden = chosen.some((e) => e.kind === "shape" && e.shadow && softEdged(e));
  const length = (v: number) => lengthText(v, unit);
  const slider = (
    label: string,
    key: "dxMm" | "dyMm" | "blurMm",
    min: number,
    max: number,
    saved: string,
  ) => (
    <PanelSlider
      label={label}
      value={num(shadow?.[key])}
      min={min}
      max={max}
      step={0.1}
      disabled={locked}
      format={length}
      onPreview={(v) => previewSelected(withShadow({ [key]: v }))}
      onCommit={() => void savePreview(saved)}
    />
  );

  return (
    <PanelSection title="Shadow">
      <PanelCheck
        label="Drop shadow"
        checked={shadow !== null}
        disabled={locked}
        onChange={(on) =>
          void changeSelected(
            (e) => ({ ...e, shadow: on ? (e.shadow ?? { ...NEW_SHADOW }) : null }),
            on ? "Added a shadow" : "Removed the shadow",
          )
        }
      />
      {shadow && (
        <>
          <ColorField
            label="Colour"
            value={shadow.color}
            swatches={swatches}
            disabled={locked}
            onPreview={(color) => previewSelected(withShadow({ color }))}
            onChange={(color) =>
              void changeSelected(withShadow({ color }), "Changed the shadow colour")
            }
          />
          {slider("Across", "dxMm", -MAX_OFFSET, MAX_OFFSET, "Moved the shadow")}
          {slider("Down", "dyMm", -MAX_OFFSET, MAX_OFFSET, "Moved the shadow")}
          {slider("Softness", "blurMm", 0, MAX_BLUR, "Changed the shadow softness")}
          <PanelSlider
            label="Strength"
            value={Math.round(num(shadow.opacity, 1) * 100)}
            min={0}
            max={100}
            step={1}
            disabled={locked}
            format={(v) => `${v}%`}
            onPreview={(v) => previewSelected(withShadow({ opacity: v / 100 }))}
            onCommit={() => void savePreview("Changed the shadow strength")}
          />
          {hidden && <p className="mt-2 text-dim text-xs">No shadow while the shape fades.</p>}
        </>
      )}
    </PanelSection>
  );
}
