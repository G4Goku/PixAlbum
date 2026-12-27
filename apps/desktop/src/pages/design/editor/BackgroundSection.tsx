import type { Background, Spread_Serialize as Spread, Texture } from "@pixalbum/bindings";
import { num } from "@pixalbum/renderer";
import { useEffect, useRef, useState } from "react";
import { pxaUrl } from "../../../lib/pxa";
import {
  previewBackground,
  saveBackground,
  setBackground,
  useBackgroundPreview,
} from "../../../store/background";
import { addDropZone, usePhotoDrag } from "../../../store/photoDrag";
import { ColorField } from "./ColorField";
import { PanelSection } from "./PanelSection";
import { PanelSlider } from "./PanelSlider";

type Kind = Background["kind"];

const KINDS: { kind: Kind; name: string }[] = [
  { kind: "color", name: "Colour" },
  { kind: "gradient", name: "Gradient" },
  { kind: "image", name: "Photo" },
  { kind: "texture", name: "Texture" },
];

const TEXTURES: { texture: Texture; name: string }[] = [
  { texture: "paper", name: "Paper" },
  { texture: "linen", name: "Linen" },
  { texture: "canvas", name: "Canvas" },
  { texture: "speckle", name: "Speckle" },
];

/** The background's own colour: what carries over when its kind changes. */
function mainColor(bg: Background): string {
  return bg.kind === "gradient" ? bg.from : bg.color;
}

/** `hex` darkened by `f` (0–1), for a texture's ink. */
function darker(hex: string, f: number): string {
  const v = Number.parseInt(hex.slice(1), 16);
  const c = [16, 8, 0].map((s) => Math.round(((v >> s) & 255) * (1 - f)));
  return `#${c.map((x) => x.toString(16).padStart(2, "0")).join("")}`.toUpperCase();
}

function made(kind: Exclude<Kind, "image">, bg: Background): Background {
  const color = mainColor(bg);
  if (kind === "color") return { kind, color };
  if (kind === "gradient") return { kind, from: color, to: darker(color, 0.3), angle: 180 };
  return { kind, texture: "paper", color, ink: darker(color, 0.25), scale: 1 };
}

const TAB =
  "flex-1 whitespace-nowrap rounded-md px-0.5 py-1 text-xs text-mist hover:text-ink aria-checked:bg-raised aria-checked:text-ink";

/**
 * The open spread's background, shown when nothing is selected: a colour, a gradient, a photo
 * (dropped from the Photos panel) or a texture, with colours from the spread's photos.
 */
export function BackgroundSection({
  spread,
  swatches,
  cover = false,
}: {
  spread: Spread;
  swatches: readonly string[];
  /** The spread is the cover's: its background runs over the whole sheet, wrap included. */
  cover?: boolean;
}) {
  const preview = useBackgroundPreview((s) => s.background);
  const bg = preview ?? spread.background;
  // The Photo tab can be open before a photo is chosen.
  const [tab, setTab] = useState<Kind>(bg.kind);
  useEffect(() => setTab(spread.background.kind), [spread.background.kind]);
  const live = (next: Background) => previewBackground(next);

  return (
    <PanelSection title="Background" hint={cover ? "The whole cover" : "This spread"}>
      <div
        role="radiogroup"
        aria-label="Background kind"
        className="flex gap-0.5 rounded-lg bg-panel p-0.5"
      >
        {KINDS.map(({ kind, name }) => (
          // biome-ignore lint/a11y/useSemanticElements: a segmented control, styled as one row.
          <button
            key={kind}
            type="button"
            role="radio"
            aria-checked={tab === kind}
            onClick={() => {
              setTab(kind);
              if (kind !== "image" && kind !== bg.kind) {
                void setBackground(made(kind, bg), `Set a ${name.toLowerCase()} background`);
              }
            }}
            className={TAB}
          >
            {name}
          </button>
        ))}
      </div>
      {tab === "color" && bg.kind === "color" && (
        <ColorField
          label="Colour"
          value={bg.color}
          swatches={swatches}
          onPreview={(color) => live({ ...bg, color })}
          onChange={(color) =>
            void setBackground({ ...bg, color }, "Changed the background colour")
          }
        />
      )}
      {tab === "gradient" && bg.kind === "gradient" && (
        <>
          <ColorField
            label="From"
            value={bg.from}
            swatches={swatches}
            onPreview={(from) => live({ ...bg, from })}
            onChange={(from) => void setBackground({ ...bg, from }, "Changed the gradient")}
          />
          <ColorField
            label="To"
            value={bg.to}
            swatches={swatches}
            onPreview={(to) => live({ ...bg, to })}
            onChange={(to) => void setBackground({ ...bg, to }, "Changed the gradient")}
          />
          <PanelSlider
            label="Direction"
            value={num(bg.angle, 180)}
            min={0}
            max={360}
            step={5}
            format={(v) => `${v}°`}
            onPreview={(angle) => live({ ...bg, angle })}
            onCommit={() => void saveBackground("Turned the gradient")}
          />
        </>
      )}
      {tab === "image" && <PhotoBackground bg={bg} swatches={swatches} />}
      {tab === "texture" && bg.kind === "texture" && (
        <>
          <div className="mt-2 grid grid-cols-4 gap-0.5">
            {TEXTURES.map(({ texture, name }) => (
              <button
                key={texture}
                type="button"
                aria-pressed={bg.texture === texture}
                onClick={() =>
                  void setBackground({ ...bg, texture }, `Set a ${name.toLowerCase()} texture`)
                }
                className="rounded-md px-1 py-1 text-mist text-xs hover:bg-raised hover:text-ink aria-pressed:bg-raised aria-pressed:text-gold"
              >
                {name}
              </button>
            ))}
          </div>
          <ColorField
            label="Colour"
            value={bg.color}
            swatches={swatches}
            onPreview={(color) => live({ ...bg, color })}
            onChange={(color) => void setBackground({ ...bg, color }, "Changed the texture colour")}
          />
          <ColorField
            label="Ink"
            value={bg.ink}
            swatches={swatches}
            onPreview={(ink) => live({ ...bg, ink })}
            onChange={(ink) => void setBackground({ ...bg, ink }, "Changed the texture ink")}
          />
          <PanelSlider
            label="Scale"
            value={num(bg.scale, 1)}
            min={0.5}
            max={3}
            step={0.1}
            format={(v) => `${v.toFixed(1)}×`}
            onPreview={(scale) => live({ ...bg, scale })}
            onCommit={() => void saveBackground("Changed the texture scale")}
          />
        </>
      )}
    </PanelSection>
  );
}

function inside(el: HTMLElement | null, x: number, y: number): boolean {
  const r = el?.getBoundingClientRect();
  return !!r && x >= r.left && x <= r.right && y >= r.top && y <= r.bottom;
}

/** A photo behind the spread: dropped on the well from the Photos panel, faded toward a colour. */
function PhotoBackground({ bg, swatches }: { bg: Background; swatches: readonly string[] }) {
  const well = useRef<HTMLDivElement>(null);
  const latest = useRef(bg);
  latest.current = bg;
  const drag = usePhotoDrag((s) => s.drag);
  useEffect(
    () =>
      addDropZone({
        contains: (x, y) => inside(well.current, x, y),
        drop: (id) => {
          const was = latest.current;
          const keep = was.kind === "image" ? { opacity: was.opacity, color: was.color } : null;
          void setBackground(
            {
              kind: "image",
              photo: { id, fp: "" },
              crop: { cx: 0.5, cy: 0.5, zoom: 1 },
              opacity: keep?.opacity ?? 1,
              color: keep?.color ?? mainColor(was),
            },
            "Set a photo background",
          );
        },
      }),
    [],
  );
  const over = drag !== null && inside(well.current, drag.x, drag.y);
  const photo = bg.kind === "image" ? bg.photo.id : null;
  return (
    <>
      <div
        ref={well}
        className={`mt-2 flex h-24 items-center justify-center overflow-hidden rounded-lg border border-dashed ${
          over ? "border-gold bg-gold/10" : "border-line"
        }`}
      >
        {photo !== null ? (
          <img src={pxaUrl("t", photo)} alt="" className="size-full object-cover" />
        ) : (
          <p className="px-3 text-center text-dim text-xs">
            Drag a photo here from the Photos panel.
          </p>
        )}
      </div>
      {bg.kind === "image" && (
        <>
          <PanelSlider
            label="Strength"
            value={num(bg.opacity, 1)}
            min={0.05}
            max={1}
            step={0.05}
            format={(v) => `${Math.round(v * 100)}%`}
            onPreview={(opacity) => previewBackground({ ...bg, opacity })}
            onCommit={() => void saveBackground("Faded the background photo")}
          />
          <ColorField
            label="Fade to"
            value={bg.color}
            swatches={swatches}
            onPreview={(color) => previewBackground({ ...bg, color })}
            onChange={(color) => void setBackground({ ...bg, color }, "Changed the fade colour")}
          />
        </>
      )}
    </>
  );
}
