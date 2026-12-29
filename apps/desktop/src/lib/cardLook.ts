/**
 * An album design's effects on its card, in CSS: fades, curved outlines and corner radii. Lengths
 * are `cqh`: shares of the card's height.
 */

import type { Fade, MaskShape } from "@pixalbum/bindings";
import { BULGE, num, WAVE } from "@pixalbum/renderer";

/** A CSS mask for a fade, as the renderers draw it (a straight ramp here). */
export function fadeCss(fade: Fade | null | undefined): string | undefined {
  if (!fade) return undefined;
  const size = num(fade.size) * 100;
  const one = (to: string) => `linear-gradient(${to}, transparent, black ${size}%)`;
  const both = (to: string) =>
    `linear-gradient(${to}, transparent, black ${size / 2}%, black ${100 - size / 2}%, transparent)`;
  switch (fade.edge) {
    case "left":
      return one("to right");
    case "right":
      return one("to left");
    case "top":
      return one("to bottom");
    case "bottom":
      return one("to top");
    case "sides":
      return both("to right");
    case "ends":
      return both("to bottom");
    case "edges":
      return `${both("to right")}, ${both("to bottom")}`;
  }
}

/** A CSS clip path for a frame's shape; none for a rectangle. */
export function clipCss(shape: MaskShape | undefined): string | undefined {
  switch (shape) {
    case "circle":
      return "circle(closest-side)";
    case "oval":
      return "ellipse(closest-side closest-side)";
    case "roundLeft":
      return polygon([...side(true), ...flat(false)]);
    case "roundRight":
      return polygon([...flat(true), ...side(false)]);
    case "lens":
      return polygon([...side(true), ...side(false)]);
    case "wave":
      return polygon([...STEPS.map((t): Point => [t, wave(t)]), [0, 1]]);
    default:
      return undefined;
  }
}

/** One radius, or one for each corner. */
export function radiusCss(
  radiusMm: number | null,
  cornersMm: readonly (number | null)[] | null | undefined,
  height: number,
): string | undefined {
  const all = cornersMm ?? [radiusMm];
  if (all.every((r) => !r)) return undefined;
  return all.map((r) => `${(num(r) / height) * 100}cqh`).join(" ");
}

type Point = [number, number];

const STEPS = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((i) => i / 10);

const polygon = (points: Point[]) =>
  `polygon(${points.map(([x, y]) => `${round(x * 100)}% ${round(y * 100)}%`).join(", ")})`;

const round = (v: number) => Math.round(v * 10) / 10;

/** The bulging left side from the bottom up, or the right one from the top down. */
const side = (left: boolean): Point[] =>
  STEPS.map((t) => {
    const bow = BULGE * (1 - 2 * t) ** 2;
    return left ? [bow, 1 - t] : [1 - bow, t];
  });

const flat = (left: boolean): Point[] =>
  left
    ? [
        [0, 1],
        [0, 0],
      ]
    : [
        [1, 0],
        [1, 1],
      ];

const wave = (t: number) => 3 * t * (1 - t) * (WAVE[0] * (1 - t) + WAVE[1] * t) + t ** 3;
