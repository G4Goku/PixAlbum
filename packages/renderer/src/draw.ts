/**
 * Draws a spread with CanvasKit, step for step like `crates/album-render` (see the renderer
 * specification in `docs/steps/step-05-editor.md`): background over the bleed box, then the
 * elements bottom first, each rotated about its centre with its opacity layer, drop shadow,
 * clipped content and inner border; text through Paragraph (`text.ts`).
 */

import type {
  Album_Serialize as Album,
  Background,
  Element_Serialize as Element,
  Shadow,
} from "@pixalbum/bindings";
import type { Canvas, CanvasKit, Image, Paint } from "canvaskit-wasm";
import { activeLook, adjustShaders, isNeutral } from "./adjust";
import { drawBrush, softBounds } from "./brush";
import { rgba } from "./color";
import { foilShader } from "./foil";
import type { FontSet } from "./fonts";
import { gradientPoints, num, spreadBox } from "./geometry";
import type { LookImage } from "./looks";
import {
  blendMode,
  clipOutline,
  drawFade,
  drawOutline,
  type Radii,
  radiiOf,
  rounded,
  shapeFade,
  softEdged,
} from "./mask";
import { ornament, ornamentPath } from "./ornaments";
import { photoPlacement } from "./placement";
import { textureShader } from "./shaders";
import { drawText } from "./text";

type PhotoElement = Extract<Element, { kind: "photo" }>;
type ShapeElement = Extract<Element, { kind: "shape" }>;
type Crop = PhotoElement["crop"];

/** Decoded photos by catalog id; `null` while one is loading or missing. */
export type ImageSource = (photoId: number) => Image | null;

export interface DrawOptions {
  /** Fills frames whose photo is not loaded yet (the editor); export leaves them empty. */
  pendingFill?: string;
  /** Fills frames with no photo in them (the editor); export leaves them empty. */
  emptyFill?: string;
  /** The fonts loaded so far; without them text is left out. */
  fonts?: FontSet;
  /** An element not drawn: the text box being edited over the canvas. */
  hide?: number;
  /** Shows album designs' sample words this strongly (the editor); without it they are left out. */
  samples?: number;
  /** Looks by id; `null` while one is loading or not known (the frame draws without it). */
  looks?: (id: string) => LookImage | null;
}

/** CanvasKit objects made while drawing, deleted together at the end. */
class Scratch {
  private items: { delete(): void }[] = [];

  constructor(readonly ck: CanvasKit) {}

  keep<T extends { delete(): void }>(item: T): T {
    this.items.push(item);
    return item;
  }

  paint(color?: string, alpha = 1): Paint {
    const p = this.keep(new this.ck.Paint());
    p.setAntiAlias(true);
    if (color) p.setColor(this.ck.Color4f(...rgba(color, alpha)));
    return p;
  }

  stroke(color: string, width: number): Paint {
    const p = this.paint(color);
    p.setStyle(this.ck.PaintStyle.Stroke);
    p.setStrokeWidth(width);
    return p;
  }

  done(): void {
    for (const item of this.items.splice(0)) item.delete();
  }
}

/**
 * Draws spread `index` onto `canvas`: millimetres scaled by `pxPerMm`, the bleed box's top-left
 * at the canvas origin (callers transform the canvas first to place it elsewhere).
 */
export function drawSpread(
  ck: CanvasKit,
  canvas: Canvas,
  album: Album,
  index: number,
  pxPerMm: number,
  images: ImageSource,
  options: DrawOptions = {},
): void {
  const spread = album.spreads[index];
  if (!spread) throw new Error(`The album has no spread ${index}.`);
  const box = spreadBox(album.preset);
  const s = new Scratch(ck);
  canvas.save();
  try {
    canvas.scale(pxPerMm, pxPerMm);
    canvas.translate(box.bleed, box.bleed);
    const area = { l: -box.bleed, t: -box.bleed, r: box.w + box.bleed, b: box.h + box.bleed };
    drawBackground(s, canvas, spread.background, area, images);
    for (const element of spread.elements) drawElement(s, canvas, element, images, options);
  } finally {
    canvas.restore();
    s.done();
  }
}

function drawBackground(
  s: Scratch,
  canvas: Canvas,
  bg: Background,
  area: { l: number; t: number; r: number; b: number },
  images: ImageSource,
): void {
  const { ck } = s;
  const rect = ck.LTRBRect(area.l, area.t, area.r, area.b);
  const paint = s.paint();
  switch (bg.kind) {
    case "color":
      paint.setColor(ck.Color4f(...rgba(bg.color)));
      break;
    case "gradient": {
      const [x0, y0, x1, y1] = gradientPoints(area, num(bg.angle, 180));
      const shader = s.keep(
        ck.Shader.MakeLinearGradient(
          [x0, y0],
          [x1, y1],
          [ck.Color4f(...rgba(bg.from)), ck.Color4f(...rgba(bg.to))],
          null,
          ck.TileMode.Clamp,
        ),
      );
      paint.setShader(shader);
      break;
    }
    case "image": {
      paint.setColor(ck.Color4f(...rgba(bg.color)));
      canvas.drawRect(rect, paint);
      const image = images(bg.photo.id);
      if (image) {
        canvas.save();
        canvas.clipRect(rect, ck.ClipOp.Intersect, true);
        drawPhoto(s, canvas, image, area, bg.crop, num(bg.opacity, 1));
        canvas.restore();
      }
      return;
    }
    case "texture":
      paint.setShader(s.keep(textureShader(ck, bg.texture, bg.color, bg.ink, num(bg.scale, 1))));
      break;
  }
  canvas.drawRect(rect, paint);
}

/**
 * Draws `image` placed in `area` by `crop`, through `adjust`, at `alpha`. The caller clips to
 * the area.
 */
function drawPhoto(
  s: Scratch,
  canvas: Canvas,
  image: Image,
  area: { l: number; t: number; r: number; b: number },
  crop: Crop,
  alpha: number,
  adjust?: PhotoElement["adjust"],
  look: LookImage | null = null,
): void {
  const { ck } = s;
  const iw = image.width();
  const ih = image.height();
  const p = photoPlacement(iw, ih, area.r - area.l, area.b - area.t, crop);
  const paint = s.paint();
  paint.setAlphaf(alpha);
  if (adjust && !isNeutral(adjust)) {
    const rect = { x: area.l + p.x, y: area.t + p.y, w: p.w, h: p.h };
    const [photo, lut, shader] = adjustShaders(ck, image, rect, adjust, look);
    s.keep(photo);
    s.keep(lut);
    paint.setShader(s.keep(shader));
    canvas.drawRect(ck.XYWHRect(rect.x, rect.y, rect.w, rect.h), paint);
    return;
  }
  canvas.drawImageRectOptions(
    image,
    ck.XYWHRect(0, 0, iw, ih),
    ck.XYWHRect(area.l + p.x, area.t + p.y, p.w, p.h),
    ck.FilterMode.Linear,
    ck.MipmapMode.None,
    paint,
  );
}

function drawElement(
  s: Scratch,
  canvas: Canvas,
  element: Element,
  images: ImageSource,
  options: DrawOptions,
): void {
  if (element.hidden || element.id === options.hide) return;
  const sample = element.kind === "text" && element.sample;
  if (sample && !options.samples) return;
  const { rect } = element;
  const w = num(rect.w);
  const h = num(rect.h);
  const cx = num(rect.x) + w / 2;
  const cy = num(rect.y) + h / 2;
  const rotation = num(element.rotation);
  const opacity = num(element.opacity, 1) * (sample ? num(options.samples) : 1);
  const blend = element.blend ?? "normal";
  const layered = opacity < 1 || blend !== "normal";
  if (layered) {
    const layer = s.paint();
    layer.setAlphaf(opacity);
    if (blend !== "normal") layer.setBlendMode(blendMode(s.ck, blend));
    canvas.saveLayer(layer);
  }
  // A soft edge (a fade or a brush edge) casts no shadow: a hard shadow under it looks wrong.
  if (element.shadow && !softEdged(element)) {
    drawShadow(s, canvas, element, element.shadow, { cx, cy, w, h, rotation }, options);
  }
  canvas.save();
  canvas.translate(cx, cy);
  canvas.rotate(rotation, 0, 0);
  canvas.translate(-w / 2, -h / 2);
  if (element.kind === "photo") drawFrame(s, canvas, element, w, h, images, options);
  else if (element.kind === "text") {
    if (options.fonts) drawText(s.ck, canvas, options.fonts, element);
  } else drawShape(s, canvas, element, w, h);
  canvas.restore();
  if (layered) canvas.restore();
}

function drawShadow(
  s: Scratch,
  canvas: Canvas,
  element: Element,
  shadow: Shadow,
  { cx, cy, w, h, rotation }: { cx: number; cy: number; w: number; h: number; rotation: number },
  options: DrawOptions,
): void {
  const { ck } = s;
  canvas.save();
  // The offset is on the page, so shadows of rotated elements all fall the same way.
  canvas.translate(cx + num(shadow.dxMm), cy + num(shadow.dyMm));
  canvas.rotate(rotation, 0, 0);
  canvas.translate(-w / 2, -h / 2);
  if (element.kind === "text") {
    // Text casts its glyphs; the shadow paint is built with the paragraph (`text.ts`).
    if (options.fonts) drawText(ck, canvas, options.fonts, element, shadow);
    canvas.restore();
    return;
  }
  const paint = s.paint(shadow.color, num(shadow.opacity, 1));
  const blur = num(shadow.blurMm);
  if (blur > 0)
    paint.setMaskFilter(s.keep(ck.MaskFilter.MakeBlur(ck.BlurStyle.Normal, blur / 2, true)));
  if (element.kind === "photo") {
    drawOutline(s, canvas, element.mask, [0, 0, w, h], radiiOf(element), paint);
  } else {
    const fill = element.fill ? paint : null;
    let stroke: Paint | null = null;
    if (element.stroke) {
      stroke = paint.copy();
      s.keep(stroke);
      stroke.setStyle(ck.PaintStyle.Stroke);
      stroke.setStrokeWidth(num(element.stroke.widthMm));
    }
    outline(s, canvas, element, w, h, fill, stroke);
  }
  canvas.restore();
}

function drawFrame(
  s: Scratch,
  canvas: Canvas,
  frame: PhotoElement,
  w: number,
  h: number,
  images: ImageSource,
  options: DrawOptions,
): void {
  const radii = radiiOf(frame);
  const mask = frame.mask;
  const soft = softEdged(frame);
  // Bounded to the frame and its anti-aliased edge, as album-render does.
  if (soft) canvas.saveLayer(s.paint(), s.ck.LTRBRect(...softBounds(w, h)));
  const box: [number, number, number, number] = [0, 0, w, h];
  if (frame.photo) {
    const image = images(frame.photo.id);
    if (image) {
      canvas.save();
      clipOutline(s, canvas, mask, w, h, radii);
      const id = activeLook(frame.adjust);
      const look = id ? (options.looks?.(id) ?? null) : null;
      const area = { l: 0, t: 0, r: w, b: h };
      drawPhoto(s, canvas, image, area, frame.crop, 1, frame.adjust, look);
      canvas.restore();
    } else if (options.pendingFill) {
      drawOutline(s, canvas, mask, box, radii, s.paint(options.pendingFill));
    }
  } else if (options.emptyFill) {
    drawOutline(s, canvas, mask, box, radii, s.paint(options.emptyFill));
  }
  const border = frame.border;
  const bw = num(border?.widthMm);
  // A soft edge draws no border: a hard line round a fade or a brush edge looks wrong.
  if (border && bw > 0 && !soft) {
    // Inside the edge: the stroke's centre line is half its width in.
    const inset = bw / 2;
    drawOutline(
      s,
      canvas,
      mask,
      [inset, inset, w - bw, h - bw],
      radii.map((r) => Math.max(r - inset, 0)) as unknown as Radii,
      s.stroke(border.color, bw),
    );
  }
  if (soft) {
    if (mask?.fade) drawFade(s, canvas, mask.fade, w, h);
    if (mask?.brush) drawBrush(s, canvas, mask.brush, mask.shape ?? "rect", w, h, radii, frame.id);
    canvas.restore();
  }
}

function drawShape(s: Scratch, canvas: Canvas, shape: ShapeElement, w: number, h: number): void {
  const fade = shapeFade(shape);
  if (fade) {
    // Bounded to the shape and the half of its outline that lies outside it.
    const out = num(shape.stroke?.widthMm) / 2;
    const [l, t, r, b] = softBounds(w, h);
    canvas.saveLayer(s.paint(), s.ck.LTRBRect(l - out, t - out, r + out, b + out));
  }
  outline(s, canvas, shape, w, h, fillPaint(s, shape, w, h), strokePaint(s, shape, w, h));
  if (fade) {
    drawFade(s, canvas, fade, w, h);
    canvas.restore();
  }
}

/** A foil paints the fill, or a line's stroke, in place of its colour. */
function fillPaint(s: Scratch, shape: ShapeElement, w: number, h: number): Paint | null {
  if (!shape.fill) return null;
  const p = s.paint(shape.fill);
  if (shape.foil && shape.shape !== "line") p.setShader(foilShader(s, shape.foil, w, h, shape.id));
  return p;
}

function strokePaint(s: Scratch, shape: ShapeElement, w: number, h: number): Paint | null {
  if (!shape.stroke) return null;
  const p = s.stroke(shape.stroke.color, num(shape.stroke.widthMm));
  if (shape.foil && shape.shape === "line") p.setShader(foilShader(s, shape.foil, w, h, shape.id));
  return p;
}

/**
 * Draws the shape's geometry: fill first, then the stroke centred on the outline. Lines run
 * from the left-middle to the right-middle and are stroke only.
 */
function outline(
  s: Scratch,
  canvas: Canvas,
  shape: ShapeElement,
  w: number,
  h: number,
  fill: Paint | null,
  stroke: Paint | null,
): void {
  const { ck } = s;
  const art = shape.shape === "ornament" ? ornament(shape.ornament) : undefined;
  const path = art ? ornamentPath(s, art, w, h) : null;
  for (const paint of [fill, stroke]) {
    if (!paint) continue;
    switch (shape.shape) {
      case "rectangle":
        canvas.drawRRect(rounded(ck, 0, 0, w, h, radiiOf(shape)), paint);
        break;
      case "ellipse":
        canvas.drawOval(ck.XYWHRect(0, 0, w, h), paint);
        break;
      case "line":
        if (paint === stroke) canvas.drawLine(0, h / 2, w, h / 2, paint);
        break;
      case "ornament":
        if (path) canvas.drawPath(path, paint);
        break;
    }
  }
}
