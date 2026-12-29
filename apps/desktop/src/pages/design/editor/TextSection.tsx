import type { Element_Serialize as Element, TextAlign } from "@pixalbum/bindings";
import { faceStyle, fontFamily, num, resolveFamily, type TextElement } from "@pixalbum/renderer";
import { AlignCenter, AlignLeft, AlignRight, Bold, Italic, PencilLine } from "lucide-react";
import { type ComponentType, useEffect, useRef, useState } from "react";
import { useFonts } from "../../../store/fonts";
import { changeSelected, previewSelected, savePreview } from "../../../store/style";
import { startTextEdit } from "../../../store/textEdit";
import { ColorField } from "./ColorField";
import { FontPicker } from "./FontPicker";
import { PanelSection } from "./PanelSection";
import { PanelSlider } from "./PanelSlider";

const ALIGNS: { align: TextAlign; name: string; Icon: ComponentType<{ className?: string }> }[] = [
  { align: "left", name: "Left", Icon: AlignLeft },
  { align: "center", name: "Centre", Icon: AlignCenter },
  { align: "right", name: "Right", Icon: AlignRight },
];

/** Text sizes the box accepts, in points (as album-doc checks). */
const MIN_PT = 1;
const MAX_PT = 500;

const TOGGLE =
  "flex items-center justify-center rounded-lg p-1.5 text-mist hover:bg-raised hover:text-ink aria-pressed:bg-raised aria-pressed:text-gold disabled:cursor-not-allowed disabled:opacity-40 disabled:hover:bg-transparent";

const asText = (patch: Partial<TextElement>) => (e: Element) =>
  e.kind === "text" ? { ...e, ...patch } : e;

const set = (patch: Partial<TextElement>, label: string) =>
  void changeSelected(asText(patch), label);

/**
 * The selected text boxes' type: family, bold and italic (where the family has them),
 * alignment, size, colour, line and letter spacing. Shows the first box's values.
 */
export function TextSection({
  chosen,
  swatches,
}: {
  chosen: readonly Element[];
  swatches: readonly string[];
}) {
  // A font added or removed changes what the boxes can take.
  useFonts((s) => s.version);
  const texts = chosen.filter((e): e is TextElement => e.kind === "text");
  const t = texts[0];
  if (!t || texts.length !== chosen.length) return null;
  const locked = texts.every((e) => e.locked);
  const missing = fontFamily(t.font) === undefined;
  const family = resolveFamily(t.font);
  const face = faceStyle(family, t.weight, t.italic);
  const hasBold = family.files["700"] !== undefined;
  const hasItalic = family.files["400i"] !== undefined;
  return (
    <PanelSection title="Text" hint={texts.length > 1 ? `${texts.length} boxes` : undefined}>
      {texts.some((e) => e.sample) && (
        <p className="mb-2 text-dim text-xs">
          Sample words do not print. Double-click them to type your own.
        </p>
      )}
      <FontPicker
        value={t.font}
        disabled={locked}
        onChange={(font) => set({ font }, `Set the text in ${font}`)}
      />
      {missing && (
        <p className="mt-1 text-ember text-xs">
          {t.font} is not installed. The text shows and prints in {family.family} until you add the
          font or pick another.
        </p>
      )}
      <div className="mt-2 flex items-center gap-0.5">
        <button
          type="button"
          aria-pressed={face.weight === 700}
          disabled={locked || !hasBold}
          onClick={() =>
            set(
              { weight: face.weight === 700 ? 400 : 700 },
              face.weight === 700 ? "Made the text regular" : "Made the text bold",
            )
          }
          title={hasBold ? "Bold" : `${family.family} has no bold`}
          aria-label="Bold"
          className={TOGGLE}
        >
          <Bold className="size-4" aria-hidden="true" />
        </button>
        <button
          type="button"
          aria-pressed={face.italic}
          disabled={locked || !hasItalic}
          onClick={() =>
            set(
              { italic: !face.italic },
              face.italic ? "Made the text upright" : "Made the text italic",
            )
          }
          title={hasItalic ? "Italic" : `${family.family} has no italic`}
          aria-label="Italic"
          className={TOGGLE}
        >
          <Italic className="size-4" aria-hidden="true" />
        </button>
        <span className="mx-1 h-4 w-px bg-line" aria-hidden="true" />
        {ALIGNS.map(({ align, name, Icon }) => (
          <button
            key={align}
            type="button"
            aria-pressed={t.align === align}
            disabled={locked}
            onClick={() => set({ align }, `Aligned the text ${name.toLowerCase()}`)}
            title={`Align ${name.toLowerCase()}`}
            aria-label={`Align ${name.toLowerCase()}`}
            className={TOGGLE}
          >
            <Icon className="size-4" aria-hidden="true" />
          </button>
        ))}
        <button
          type="button"
          disabled={locked || texts.length !== 1}
          onClick={() => startTextEdit(t)}
          title="Edit the words (double-click the box, or Enter)"
          aria-label="Edit the words"
          className={`${TOGGLE} ml-auto`}
        >
          <PencilLine className="size-4" aria-hidden="true" />
        </button>
      </div>
      <SizeField value={num(t.sizePt, 18)} disabled={locked} />
      <ColorField
        label="Colour"
        value={t.color}
        swatches={swatches}
        onPreview={(color) => previewSelected(asText({ color }))}
        onChange={(color) => set({ color }, "Changed the text colour")}
      />
      <PanelSlider
        label="Line spacing"
        value={num(t.lineHeight, 1.2)}
        min={0.7}
        max={3}
        step={0.05}
        disabled={locked}
        format={(v) => `× ${v.toFixed(2)}`}
        onPreview={(lineHeight) => previewSelected(asText({ lineHeight }))}
        onCommit={() => void savePreview("Changed the line spacing")}
      />
      <PanelSlider
        label="Letter spacing"
        value={num(t.letterSpacing)}
        min={-5}
        max={30}
        step={0.5}
        disabled={locked}
        format={(v) => `${v} pt`}
        onPreview={(letterSpacing) => previewSelected(asText({ letterSpacing }))}
        onCommit={() => void savePreview("Changed the letter spacing")}
      />
    </PanelSection>
  );
}

/** The size in points: typed, saved on Enter or on leaving the field. */
function SizeField({ value, disabled }: { value: number; disabled: boolean }) {
  const [text, setText] = useState(String(value));
  const cancelled = useRef(false);
  useEffect(() => setText(String(Math.round(value * 10) / 10)), [value]);
  const save = () => {
    if (cancelled.current) {
      cancelled.current = false;
      return;
    }
    const size = Number(text.replace(",", "."));
    if (!Number.isFinite(size) || size < MIN_PT || size > MAX_PT) {
      setText(String(value));
      return;
    }
    if (size !== value) set({ sizePt: size }, "Changed the text size");
  };
  return (
    <label className="mt-2 flex items-center gap-2">
      <span className="w-16 shrink-0 text-mist text-sm">Size</span>
      <input
        type="text"
        inputMode="decimal"
        value={text}
        disabled={disabled}
        onChange={(e) => setText(e.target.value)}
        onBlur={save}
        onKeyDown={(e) => {
          if (e.key === "Enter") e.currentTarget.blur();
          if (e.key === "Escape") {
            cancelled.current = true;
            setText(String(value));
            e.currentTarget.blur();
          }
        }}
        className="w-16 rounded-md border border-line bg-panel px-2 py-1 text-ink text-sm tabular-nums disabled:opacity-40"
      />
      <span className="text-dim text-sm">pt</span>
    </label>
  );
}
