import type {
  Element_Serialize as Element,
  Preset,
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
  ArrowDown,
  ArrowDownToLine,
  ArrowUp,
  ArrowUpToLine,
  Copy,
  Trash2,
} from "lucide-react";
import { type ComponentType, useMemo } from "react";
import { lengthText } from "../../../lib/album";
import { type AlignHow, pageBoxes, type Stack, subject } from "../../../lib/editor/align";
import { spreadGuides } from "../../../lib/editor/guides";
import { shortcutKeys } from "../../../lib/shortcuts";
import {
  alignSelected,
  deleteSelected,
  distributeSelected,
  duplicateSelected,
  restackSelected,
  useElements,
} from "../../../store/elements";
import { BackgroundSection } from "./BackgroundSection";
import { PanelSection } from "./PanelSection";
import { PhotoSection } from "./PhotoSection";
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

const ORDER: { how: Stack; name: string; keys: string; Icon: Icon }[] = [
  { how: "front", name: "Bring to front", keys: "Mod+]", Icon: ArrowUpToLine },
  { how: "forward", name: "Bring forward", keys: "]", Icon: ArrowUp },
  { how: "backward", name: "Send backward", keys: "[", Icon: ArrowDown },
  { how: "back", name: "Send to back", keys: "Mod+[", Icon: ArrowDownToLine },
];

/** Slider ranges in millimetres. */
const MAX: Record<SpacingKind, number> = { gap: 30, margin: 40 };

const BUTTON =
  "flex items-center justify-center rounded-lg p-2 text-mist hover:bg-raised hover:text-ink disabled:cursor-not-allowed disabled:opacity-40 disabled:hover:bg-transparent";

const keys = (shortcut: string) => shortcutKeys(shortcut).join("+");

/**
 * Beside the canvas: the selection's photo or text, then align, distribute and stack it,
 * duplicate or delete it, and set the gap and margin of its layout (or the whole spread's).
 * With nothing selected it starts with the spread's background.
 */
export function ArrangePanel({
  preset,
  spread,
  elements,
}: {
  preset: Preset;
  spread: Spread | undefined;
  elements: readonly Element[];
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
    <aside
      aria-label="Arrange"
      className="flex w-60 shrink-0 flex-col gap-5 overflow-y-auto border-line border-l bg-canvas p-4"
    >
      <p className="text-ink text-sm">{summary}</p>
      {chosen.length === 0 && spread && <BackgroundSection spread={spread} swatches={swatches} />}
      <PhotoSection chosen={chosen} />
      <TextSection chosen={chosen} swatches={swatches} />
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
      <PanelSection title="Order">
        <div className="grid grid-cols-6">
          {ORDER.map(({ how, name, keys: k, Icon }) => (
            <button
              key={how}
              type="button"
              disabled={chosen.length === 0}
              onClick={() => void restackSelected(how)}
              title={`${name} (${keys(k)})`}
              aria-label={name}
              className={BUTTON}
            >
              <Icon className="size-4" aria-hidden="true" />
            </button>
          ))}
          <button
            type="button"
            disabled={chosen.length === 0}
            onClick={() => void duplicateSelected()}
            title={`Duplicate (${keys("Mod+D")})`}
            aria-label="Duplicate"
            className={BUTTON}
          >
            <Copy className="size-4" aria-hidden="true" />
          </button>
          <button
            type="button"
            disabled={chosen.length === 0}
            onClick={() => void deleteSelected()}
            title="Delete (Del)"
            aria-label="Delete"
            className={BUTTON}
          >
            <Trash2 className="size-4" aria-hidden="true" />
          </button>
        </div>
      </PanelSection>
      <SpacingSection
        elements={elements}
        pages={pages}
        unit={preset.unit}
        whole={chosen.length === 0}
      />
    </aside>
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
