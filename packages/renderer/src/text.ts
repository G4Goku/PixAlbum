/**
 * Text boxes, as `crates/album-render/src/text.rs` draws them: Skia Paragraph with only the
 * bundled fonts and the user's own, laid out in hundredths of a millimetre, wrapped to the box
 * width, drawn from the box's top-left and never clipped.
 */

import type { Element_Serialize as Element, Shadow } from "@pixalbum/bindings";
import type { Canvas, CanvasKit, Paragraph } from "canvaskit-wasm";
import { rgba } from "./color";
import { type FontSet, textFaces } from "./fonts";
import { num } from "./geometry";

export type TextElement = Extract<Element, { kind: "text" }>;

/**
 * Paragraph works in hundredths of a millimetre: FreeType keeps font sizes in 1/64 units, so finer
 * units keep its advances within 0.005 mm of DirectWrite's (native Skia on Windows) over a line.
 */
export const UNITS_PER_MM = 100;
/** Millimetres in a typographic point. */
export const MM_PER_PT = 25.4 / 72;

const facesOf = (t: TextElement) => textFaces(t.font, num(t.weight, 400), Boolean(t.italic));

/** What changes a paragraph's look; the cache key. */
function key(t: TextElement, shadow: Shadow | null): string {
  return JSON.stringify([
    t.text,
    // Not its name: an own font can be added, changed or removed.
    facesOf(t).families[0],
    t.sizePt,
    t.color,
    t.align,
    t.weight,
    t.italic,
    t.lineHeight,
    t.letterSpacing,
    t.rect.w,
    shadow && [shadow.color, shadow.opacity, shadow.blurMm],
  ]);
}

/** The box's text laid out to its width in layout units; `shadow` paints it as its shadow. */
export function paragraph(
  ck: CanvasKit,
  fonts: FontSet,
  t: TextElement,
  shadow: Shadow | null = null,
): Paragraph | null {
  if (!t.text) return null;
  return fonts.paragraph(key(t, shadow), () => build(ck, fonts, t, shadow));
}

function build(ck: CanvasKit, fonts: FontSet, t: TextElement, shadow: Shadow | null): Paragraph {
  const { face, families } = facesOf(t);
  const k = UNITS_PER_MM;
  const textStyle = new ck.TextStyle({
    color: ck.Color4f(...rgba(t.color)),
    fontFamilies: families,
    fontSize: num(t.sizePt) * MM_PER_PT * k,
    fontStyle: {
      weight: face.weight === 700 ? ck.FontWeight.Bold : ck.FontWeight.Normal,
      width: ck.FontWidth.Normal,
      slant: face.italic ? ck.FontSlant.Italic : ck.FontSlant.Upright,
    },
    letterSpacing: num(t.letterSpacing) * MM_PER_PT * k,
    heightMultiplier: num(t.lineHeight, 1.2),
    halfLeading: true,
  });
  const style = new ck.ParagraphStyle({
    textAlign:
      t.align === "center"
        ? ck.TextAlign.Center
        : t.align === "right"
          ? ck.TextAlign.Right
          : ck.TextAlign.Left,
    disableHinting: true,
    applyRoundingHack: false,
    textStyle,
  });
  const builder = ck.ParagraphBuilder.MakeFromFontCollection(style, fonts.collection);
  const paints: { delete(): void }[] = [];
  try {
    if (shadow) {
      const fg = new ck.Paint();
      fg.setAntiAlias(true);
      fg.setColor(ck.Color4f(...rgba(shadow.color, num(shadow.opacity, 1))));
      const blur = num(shadow.blurMm);
      // Text paints in layout units, so its blur is scaled up to stay the same in mm.
      if (blur > 0) {
        const mask = ck.MaskFilter.MakeBlur(ck.BlurStyle.Normal, (blur / 2) * k, true);
        fg.setMaskFilter(mask);
        paints.push(mask);
      }
      const bg = new ck.Paint();
      bg.setColor(ck.TRANSPARENT);
      paints.push(fg, bg);
      builder.pushPaintStyle(textStyle, fg, bg);
    } else {
      builder.pushStyle(textStyle);
    }
    builder.addText(t.text);
    const p = builder.build();
    p.layout(num(t.rect.w) * k);
    return p;
  } finally {
    builder.delete();
    for (const p of paints) p.delete();
  }
}

/** Draws the box's text with its top-left at the origin (millimetres). */
export function drawText(
  ck: CanvasKit,
  canvas: Canvas,
  fonts: FontSet,
  t: TextElement,
  shadow: Shadow | null = null,
): void {
  const p = paragraph(ck, fonts, t, shadow);
  if (!p) return;
  canvas.save();
  canvas.scale(1 / UNITS_PER_MM, 1 / UNITS_PER_MM);
  canvas.drawParagraph(p, 0, 0);
  canvas.restore();
}

/** The height the text needs, in millimetres (0 without text). */
export function textHeight(ck: CanvasKit, fonts: FontSet, t: TextElement): number {
  return textMetrics(ck, fonts, t)?.heightMm ?? 0;
}

export interface TextMetrics {
  heightMm: number;
  /** The longest line. */
  widthMm: number;
  lines: number;
}

/** The laid-out text (`null` without text), as `album-render`'s `Fonts::measure`. */
export function textMetrics(ck: CanvasKit, fonts: FontSet, t: TextElement): TextMetrics | null {
  const p = paragraph(ck, fonts, t);
  if (!p) return null;
  return {
    heightMm: p.getHeight() / UNITS_PER_MM,
    widthMm: p.getLongestLine() / UNITS_PER_MM,
    lines: p.getLineMetrics().length,
  };
}
