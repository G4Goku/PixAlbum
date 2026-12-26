import type { Element_Serialize as Element, Stroke, Unit } from "@pixalbum/bindings";
import { num } from "@pixalbum/renderer";
import { lengthText } from "../../../lib/album";
import { shapeOf } from "../../../lib/editor/mask";
import { hasCorners } from "../../../lib/editor/style";
import { changeSelected, previewSelected, savePreview } from "../../../store/style";
import { BlendField } from "./BlendField";
import { ColorField } from "./ColorField";
import { FoilField } from "./FoilField";
import { PanelCheck } from "./PanelCheck";
import { PanelSection } from "./PanelSection";
import { PanelSlider } from "./PanelSlider";

/** Slider ranges in millimetres. */
const MAX_RADIUS = 30;
const MAX_LINE = 10;
/** A line can be thin but not gone. */
const MIN_LINE_SHAPE = 0.1;
/** New lines: white borders round photos, ink outlines round shapes. */
const newLine = (e: Element): Stroke => ({
  widthMm: 0.5,
  color: e.kind === "photo" ? "#FFFFFF" : "#151417",
});
const NEW_FILL = "#D9D6D0";

const lineOf = (e: Element): Stroke | null =>
  e.kind === "photo" ? e.border : e.kind === "shape" ? e.stroke : null;

const isLine = (e: Element) => e.kind === "shape" && e.shape === "line";

function withLine(e: Element, line: Stroke | null): Element {
  if (e.kind === "photo") return { ...e, border: line };
  if (e.kind !== "shape") return e;
  if (e.shape === "line") {
    const width = Math.max(MIN_LINE_SHAPE, num(line?.widthMm));
    return {
      ...e,
      stroke: { color: line?.color ?? e.stroke?.color ?? newLine(e).color, widthMm: width },
    };
  }
  return { ...e, stroke: line };
}

const fills = (e: Element) => e.kind === "shape" && e.shape !== "line";
/** Ornaments are always filled: only their colour changes. */
const withFill = (fill: string | null) => (e: Element) =>
  fills(e) && (fill !== null || e.kind !== "shape" || e.shape !== "ornament") ? { ...e, fill } : e;
const isOrnament = (e: Element) => e.kind === "shape" && e.shape === "ornament";
const foiled = (e: Element) => e.kind === "shape" && !!e.foil;

/** What the line around the selection is called: a frame's border, a shape's outline. */
function lineWord(lined: readonly Element[]): string {
  if (lined.every((e) => e.kind === "photo")) return "border";
  return lined.every(isLine) ? "line" : "outline";
}

/**
 * How the selection looks: opacity, rounded corners (frames and rectangles), the border or
 * outline, the fill and finish of shapes and the blend mode. Shows the first element's values; changes go to every
 * selected element they apply to.
 */
export function StyleSection({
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
  // An oval, circle or arch frame has no corners to round.
  const cornered = chosen.filter((e) => hasCorners(e) && shapeOf(e) === "rect");
  const lined = chosen.filter((e) => e.kind !== "text");
  const filled = chosen.filter(fills);
  const word = lineWord(lined);
  const line = lined[0] ? lineOf(lined[0]) : null;
  const fill = filled[0]?.kind === "shape" ? filled[0].fill : null;
  const length = (v: number) => lengthText(v, unit);

  return (
    <PanelSection title="Style" hint={locked ? "Locked" : undefined}>
      <PanelSlider
        label="Opacity"
        value={Math.round(num(first.opacity, 1) * 100)}
        min={0}
        max={100}
        step={1}
        disabled={locked}
        format={(v) => `${v}%`}
        onPreview={(v) => previewSelected((e) => ({ ...e, opacity: v / 100 }))}
        onCommit={() => void savePreview("Changed the opacity")}
      />
      {cornered[0] && (
        <PanelSlider
          label="Corners"
          value={num((cornered[0] as { radiusMm: number | null }).radiusMm)}
          min={0}
          max={MAX_RADIUS}
          step={0.5}
          disabled={locked}
          format={(v) => (v === 0 ? "Square" : length(v))}
          onPreview={(v) => previewSelected((e) => (hasCorners(e) ? { ...e, radiusMm: v } : e))}
          onCommit={(v) =>
            void savePreview(v === 0 ? "Squared the corners" : "Rounded the corners")
          }
        />
      )}
      {lined[0] && (
        <>
          <PanelSlider
            label={`${capital(word)} width`}
            value={num(line?.widthMm)}
            min={0}
            max={MAX_LINE}
            step={0.1}
            disabled={locked}
            format={(v) => (v === 0 ? "None" : length(v))}
            onPreview={(v) =>
              previewSelected((e) =>
                e.kind === "text"
                  ? e
                  : withLine(e, v > 0 ? { ...(lineOf(e) ?? newLine(e)), widthMm: v } : null),
              )
            }
            onCommit={(v) =>
              void savePreview(v === 0 ? `Removed the ${word}` : `Changed the ${word} width`)
            }
          />
          {line && (
            <ColorField
              label={capital(word)}
              value={line.color}
              swatches={swatches}
              disabled={locked}
              onPreview={(color) => previewSelected((e) => recolour(e, color))}
              onChange={(color) =>
                void changeSelected((e) => recolour(e, color), `Changed the ${word} colour`)
              }
            />
          )}
        </>
      )}
      {filled[0] && (
        <>
          {!filled.every(isOrnament) && (
            <PanelCheck
              label="Filled"
              checked={fill !== null}
              disabled={locked}
              onChange={(on) =>
                void changeSelected(
                  withFill(on ? NEW_FILL : null),
                  on ? "Filled the shape" : "Removed the fill",
                )
              }
            />
          )}
          {fill !== null && !foiled(filled[0]) && (
            <ColorField
              label="Fill"
              value={fill}
              swatches={swatches}
              disabled={locked}
              onPreview={(color) => previewSelected(withFill(color))}
              onChange={(color) => void changeSelected(withFill(color), "Changed the fill colour")}
            />
          )}
        </>
      )}
      <FoilField chosen={chosen} locked={locked} />
      <BlendField chosen={chosen} locked={locked} />
    </PanelSection>
  );
}

function recolour(e: Element, color: string): Element {
  const l = lineOf(e);
  return l ? withLine(e, { ...l, color }) : e;
}

function capital(s: string): string {
  return s.charAt(0).toUpperCase() + s.slice(1);
}
