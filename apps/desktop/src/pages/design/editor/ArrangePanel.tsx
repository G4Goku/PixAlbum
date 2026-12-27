import type {
  AlbumView_Serialize as AlbumView,
  Element_Serialize as Element,
  Preset_Serialize as Preset,
  Spread_Serialize as Spread,
} from "@pixalbum/bindings";
import {
  AlignCenterHorizontal,
  AlignCenterVertical,
  AlignEndHorizontal,
  AlignEndVertical,
  AlignHorizontalDistributeCenter,
  AlignStartHorizontal,
  AlignStartVertical,
  AlignVerticalDistributeCenter,
} from "lucide-react";
import { type ComponentType, useMemo } from "react";
import { lengthText } from "../../../lib/album";
import { type AlignHow, pageBoxes, subject } from "../../../lib/editor/align";
import { spreadGuides } from "../../../lib/editor/guides";
import { alignSelected, distributeSelected, useElements } from "../../../store/elements";
import { AdjustSection } from "./AdjustSection";
import { BackgroundSection } from "./BackgroundSection";
import { CoverSection } from "./CoverSection";
import { MaskSection } from "./MaskSection";
import { OrderSection } from "./OrderSection";
import { PanelSection } from "./PanelSection";
import { PhotoSection } from "./PhotoSection";
import { ShadowSection } from "./ShadowSection";
import { StyleSection } from "./StyleSection";
import { TextSection } from "./TextSection";
import { type SpacingKind, useSpacing } from "./useSpacing";
import { useSwatches } from "./useSwatches";

type Icon = ComponentType<{ className?: string }>;

const ALIGN: { how: AlignHow; name: string; Icon: Icon }[] = [
  { how: "left", name: "Left edges", Icon: AlignStartVertical },
  { how: "center", name: "Centres across", Icon: AlignCenterVertical },
  { how: "right", name: "Right edges", Icon: AlignEndVertical },
  { how: "top", name: "Top edges", Icon: AlignStartHorizontal },
  { how: "middle", name: "Centres down", Icon: AlignCenterHorizontal },
  { how: "bottom", name: "Bottom edges", Icon: AlignEndHorizontal },
];

/** Slider ranges in millimetres. */
const MAX: Record<SpacingKind, number> = { gap: 30, margin: 40 };

const BUTTON =
  "flex items-center justify-center rounded-lg p-2 text-mist hover:bg-raised hover:text-ink disabled:cursor-not-allowed disabled:opacity-40 disabled:hover:bg-transparent";

/**
 * The Arrange tab right of the canvas: the selection's photo or text, its shape and fade, its
 * style (with the blend mode) and shadow, then align,
 * distribute and stack it, duplicate, delete, group, lock or hide it, and set the gap and margin
 * of its layout (or the whole spread's).
 * With nothing selected it starts with the spread's background (on the cover, the cover's sizes first).
 */
export function ArrangePanel({
  preset,
  spread,
  elements,
  cover,
}: {
  preset: Preset;
  spread: Spread | undefined;
  elements: readonly Element[];
  cover: AlbumView | null;
}) {
  const swatches = useSwatches(spread);
  const selection = useElements((s) => s.selection);
  const pages = useMemo(() => pageBoxes(spreadGuides(preset)), [preset]);
  const chosen = useMemo(() => {
    const ids = new Set(selection);
    return elements.filter((e) => ids.has(e.id));
  }, [elements, selection]);
  const movable = chosen.filter((e) => !e.locked);
  const summary = chosen.length === 0 ? "Nothing selected" : capital(subject(chosen));

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto p-4">
      <p className="text-ink text-sm">{summary}</p>
      {chosen.length === 0 && cover && <CoverSection view={cover} />}
      {chosen.length === 0 && spread && (
        <BackgroundSection spread={spread} swatches={swatches} cover={cover !== null} />
      )}
      <PhotoSection chosen={chosen} />
      <AdjustSection chosen={chosen} />
      <MaskSection chosen={chosen} />
      <TextSection chosen={chosen} swatches={swatches} />
      <StyleSection chosen={chosen} swatches={swatches} unit={preset.unit} />
      <ShadowSection chosen={chosen} swatches={swatches} unit={preset.unit} />
      <PanelSection
        title="Align"
        hint={chosen.length === 1 ? "To its page" : chosen.length > 1 ? "To each other" : undefined}
      >
        <div className="grid grid-cols-6">
          {ALIGN.map(({ how, name, Icon }) => (
            <button
              key={how}
              type="button"
              disabled={movable.length === 0}
              onClick={() => void alignSelected(how, pages)}
              title={`Align ${name.toLowerCase()}`}
              aria-label={`Align ${name.toLowerCase()}`}
              className={BUTTON}
            >
              <Icon className="size-4" aria-hidden="true" />
            </button>
          ))}
        </div>
        <div className="mt-1 grid grid-cols-6">
          <button
            type="button"
            disabled={movable.length < 3}
            onClick={() => void distributeSelected("x")}
            title="Space evenly across (3 or more)"
            aria-label="Space evenly across"
            className={BUTTON}
          >
            <AlignHorizontalDistributeCenter className="size-4" aria-hidden="true" />
          </button>
          <button
            type="button"
            disabled={movable.length < 3}
            onClick={() => void distributeSelected("y")}
            title="Space evenly down (3 or more)"
            aria-label="Space evenly down"
            className={BUTTON}
          >
            <AlignVerticalDistributeCenter className="size-4" aria-hidden="true" />
          </button>
        </div>
      </PanelSection>
      <OrderSection elements={elements} chosen={chosen} />
      <SpacingSection
        elements={elements}
        pages={pages}
        unit={preset.unit}
        whole={chosen.length === 0}
      />
    </div>
  );
}

function SpacingSection({
  elements,
  pages,
  unit,
  whole,
}: {
  elements: readonly Element[];
  pages: ReturnType<typeof pageBoxes>;
  unit: Preset["unit"];
  whole: boolean;
}) {
  const spacing = useSpacing(elements, pages);
  return (
    <PanelSection title="Spacing" hint={whole ? "Whole spread" : "Selection"}>
      {spacing.empty ? (
        <p className="text-dim text-xs">
          {whole
            ? "Add photo frames or shapes to space them out."
            : "Only upright frames and shapes are spaced; lines and turned ones stay put."}
        </p>
      ) : (
        (["gap", "margin"] as const).map((kind) => {
          const value = spacing.value(kind);
          const max = Math.max(MAX[kind], Math.ceil(value ?? 0));
          return (
            <label key={kind} className="mt-2 block first:mt-0">
              <span className="flex justify-between text-sm">
                <span className="text-mist">{kind === "gap" ? "Gap" : "Margin"}</span>
                <span className="text-ink tabular-nums">
                  {value === null ? "No neighbours" : lengthText(value, unit)}
                </span>
              </span>
              <input
                type="range"
                min={0}
                max={max}
                step={0.5}
                value={value ?? 0}
                disabled={value === null}
                onChange={(e) => spacing.change(kind, Number(e.target.value))}
                onPointerUp={spacing.end}
                onKeyUp={spacing.end}
                onBlur={spacing.end}
                className="mt-1 w-full accent-gold disabled:opacity-40"
              />
            </label>
          );
        })
      )}
    </PanelSection>
  );
}

const capital = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
