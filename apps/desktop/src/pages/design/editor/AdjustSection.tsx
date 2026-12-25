import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { isNeutral, lookAmount, num } from "@pixalbum/renderer";
import { Plus, RotateCcw, Trash2 } from "lucide-react";
import {
  type AdjustKey,
  adjustable,
  adjustOf,
  amountText,
  exposureText,
  MAX_AMOUNT,
  MAX_EXPOSURE,
  percentText,
  withAdjust,
} from "../../../lib/editor/adjust";
import { LOOKS, lookName } from "../../../lib/editor/looks";
import { useLooks } from "../../../store/looks";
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
 * The selected photos' adjustments: exposure, contrast, warmth, saturation, black and white, and
 * a look with its amount. They change how the photo prints, never the original. Shows the first
 * photo's values.
 */
export function AdjustSection({ chosen }: { chosen: readonly Element[] }) {
  const own = useLooks((s) => s.project);
  const busy = useLooks((s) => s.busy);
  const photos = chosen.filter(adjustable);
  const first = photos[0];
  if (!first) return null;
  const locked = photos.every((e) => e.locked);
  const a = adjustOf(first);
  const plain = photos.every((e) => isNeutral(e.adjust));
  const ownLook = own.find((l) => l.id === a.look);
  const name = ownLook?.name ?? (a.look ? lookName(a.look) : "");
  const pick = (id: string, title: string) =>
    void changeSelected(
      withAdjust({ look: id || null }),
      id ? `Gave the photo the ${title} look` : "Took the look off",
    );
  const chip = (id: string, title: string) => (
    <button
      key={id || "none"}
      type="button"
      disabled={locked}
      aria-pressed={(a.look ?? "") === id}
      onClick={() => pick(id, title)}
      title={title}
      className="truncate rounded-md px-1 py-1 text-left text-mist text-xs hover:bg-raised hover:text-ink disabled:cursor-not-allowed disabled:opacity-40 aria-pressed:bg-raised aria-pressed:text-gold"
    >
      {title}
    </button>
  );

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
      <fieldset className="mt-3">
        <legend className="text-mist text-xs">Look</legend>
        <div className="mt-1 grid grid-cols-2 gap-0.5">
          {[{ id: "", name: "None" }, ...LOOKS].map((l) => chip(l.id, l.name))}
        </div>
        {own.length > 0 && (
          <>
            <div className="mt-2 text-mist text-xs">This project</div>
            <div className="mt-1 grid grid-cols-2 gap-0.5">
              {own.map((l) => chip(l.id, l.name))}
            </div>
          </>
        )}
        <div className="mt-1.5 flex items-center justify-between gap-2">
          <button
            type="button"
            disabled={busy}
            onClick={() => void useLooks.getState().importLook()}
            className="flex items-center gap-1 rounded-md text-mist text-xs hover:text-ink disabled:opacity-40"
          >
            <Plus className="size-3.5" aria-hidden="true" />
            Import a look…
          </button>
          {ownLook && (
            <button
              type="button"
              disabled={busy}
              onClick={() => void useLooks.getState().removeLook(ownLook.id)}
              className="flex items-center gap-1 rounded-md text-mist text-xs hover:text-ink disabled:opacity-40"
            >
              <Trash2 className="size-3.5" aria-hidden="true" />
              Remove from project
            </button>
          )}
        </div>
      </fieldset>
      {a.look && (
        <PanelSlider
          label={`${name} amount`}
          value={lookAmount(a)}
          min={0}
          max={MAX_AMOUNT}
          step={1}
          disabled={locked}
          format={percentText}
          onPreview={(v) => previewSelected(withAdjust({ lookAmount: v }))}
          onCommit={() => void savePreview("Changed the look's amount")}
        />
      )}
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
