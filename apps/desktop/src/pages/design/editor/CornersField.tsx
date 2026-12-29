import type { Element_Serialize as Element, Unit } from "@pixalbum/bindings";
import { num } from "@pixalbum/renderer";
import { lengthText } from "../../../lib/album";
import { type Corners, cornersOf, withCorners } from "../../../lib/editor/style";
import { changeSelected, previewSelected, savePreview } from "../../../store/style";
import { PanelCheck } from "./PanelCheck";
import { PanelSlider } from "./PanelSlider";

/** The slider's range in millimetres. */
const MAX_RADIUS = 30;
const NAMES = ["Top left", "Top right", "Bottom right", "Bottom left"] as const;

/** Rounded corners of frames and rectangles: one radius for all, or one for each corner. */
export function CornersField({
  chosen,
  locked,
  unit,
}: {
  chosen: readonly Element[];
  locked: boolean;
  unit: Unit;
}) {
  const first = chosen[0];
  if (!first) return null;
  const corners = cornersOf(first);
  const each = "cornersMm" in first && !!first.cornersMm;
  const slider = (label: string, value: number, change: (v: number) => (e: Element) => Element) => (
    <PanelSlider
      key={label}
      label={label}
      value={value}
      min={0}
      max={Math.max(MAX_RADIUS, Math.ceil(value))}
      step={0.5}
      disabled={locked}
      format={(v) => (v === 0 ? "Square" : lengthText(v, unit))}
      onPreview={(v) => previewSelected(change(v))}
      onCommit={(v) => void savePreview(v === 0 ? "Squared the corners" : "Rounded the corners")}
    />
  );
  return (
    <>
      {each
        ? NAMES.map((name, i) =>
            slider(name, num(corners[i]), (v) => (e) => {
              const next: Corners = [...cornersOf(e)];
              next[i] = v;
              return withCorners(next)(e);
            }),
          )
        : slider("Corners", num(corners[0]), (v) => withCorners(null, v))}
      <PanelCheck
        label="Each corner on its own"
        checked={each}
        disabled={locked}
        onChange={(on) =>
          void changeSelected(
            (e) => (on ? withCorners(cornersOf(e))(e) : withCorners(null, cornersOf(e)[0])(e)),
            on ? "Set each corner on its own" : "Made the corners the same",
          )
        }
      />
    </>
  );
}
