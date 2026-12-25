import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { isNeutral, num } from "@pixalbum/renderer";
import { RotateCcw } from "lucide-react";
import {
  type AdjustKey,
  adjustable,
  adjustOf,
  amountText,
  exposureText,
  MAX_AMOUNT,
  MAX_EXPOSURE,
  withAdjust,
} from "../../../lib/editor/adjust";
import { changeSelected, previewSelected, savePreview } from "../../../store/style";
import { PanelCheck } from "./PanelCheck";
import { PanelSection } from "./PanelSection";
import { PanelSlider } from "./PanelSlider";

const SLIDERS: { key: AdjustKey; label: string; max: number; step: number }[] = [
  { key: "exposure", label: "Exposure", max: MAX_EXPOSURE, step: 0.05 },
  { key: "contrast", label: "Contrast", max: MAX_AMOUNT, step: 1 },
  { key: "warmth", label: "Warmth", max: MAX_AMOUNT, step: 1 },
  { key: "saturation", label: "Saturation", max: MAX_AMOUNT, step: 1 },
];

/**
 * The selected photos' adjustments: exposure, contrast, warmth, saturation, black and white.
 * They change how the photo prints, never the original. Shows the first photo's values.
 */
export function AdjustSection({ chosen }: { chosen: readonly Element[] }) {
  const photos = chosen.filter(adjustable);
  const first = photos[0];
  if (!first) return null;
  const locked = photos.every((e) => e.locked);
  const a = adjustOf(first);
  const plain = photos.every((e) => isNeutral(e.adjust));

  return (
    <PanelSection title="Adjust">
      {SLIDERS.map(({ key, label, max, step }) => (
        <PanelSlider
          key={key}
          label={label}
          value={num(a[key])}
          min={-max}
          max={max}
          step={step}
          disabled={locked}
          format={key === "exposure" ? exposureText : amountText}
          onPreview={(v) => previewSelected(withAdjust({ [key]: v }))}
          onCommit={() => void savePreview(`Changed the ${label.toLowerCase()}`)}
        />
      ))}
      <PanelCheck
        label="Black and white"
        checked={a.mono}
        disabled={locked}
        onChange={(mono) =>
          void changeSelected(
            withAdjust({ mono }),
            mono ? "Made black and white" : "Put the colour back",
          )
        }
      />
      <button
        type="button"
        disabled={locked || plain}
        onClick={() => void changeSelected(withAdjust(null), "Reset the adjustments")}
        className="mt-3 flex items-center gap-1.5 rounded-md text-mist text-xs hover:text-ink disabled:cursor-not-allowed disabled:opacity-40"
      >
        <RotateCcw className="size-3.5" aria-hidden="true" />
        Reset adjustments
      </button>
    </PanelSection>
  );
}
