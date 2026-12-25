/**
 * Photo adjustments on frames: exposure, contrast, warmth, saturation, black and white, a look
 * and its amount. They live in the album document; the renderers draw them through
 * `assets/shaders/adjust.sksl`.
 */

import type { Adjust_Serialize as Adjust, Element_Serialize as Element } from "@pixalbum/bindings";
import { isNeutral } from "@pixalbum/renderer";

export const NEUTRAL: Adjust = {
  exposure: 0,
  contrast: 0,
  warmth: 0,
  saturation: 0,
  mono: false,
  lookAmount: 100,
};

/** Exposure in stops, either way. */
export const MAX_EXPOSURE = 2;
/** Contrast, warmth and saturation run from −100 to +100; a look's amount from 0 to 100. */
export const MAX_AMOUNT = 100;

export type AdjustKey = "exposure" | "contrast" | "warmth" | "saturation";

/** A frame the adjustments apply to: a photo frame with a photo in it. */
export function adjustable(e: Element): e is Extract<Element, { kind: "photo" }> {
  return e.kind === "photo" && e.photo !== null;
}

/** The element's adjustments, neutral when it has none. */
export function adjustOf(e: Element): Adjust {
  return adjustable(e) && e.adjust ? e.adjust : NEUTRAL;
}

/** A change to adjustments; `look: null` takes the look off. */
export type AdjustPatch = Partial<Omit<Adjust, "look">> & { look?: string | null };

/** Applies `patch` to photo frames with photos; neutral adjustments are dropped. */
export const withAdjust =
  (patch: AdjustPatch | null) =>
  (e: Element): Element => {
    if (!adjustable(e)) return e;
    const { look, ...values } = patch ?? {};
    const merged: Adjust = patch === null ? NEUTRAL : { ...adjustOf(e), ...values };
    const { look: old, ...noLook } = merged;
    const kept = look === undefined ? old : look;
    const next: Adjust = kept ? { ...noLook, look: kept } : noLook;
    const { adjust: _, ...rest } = e;
    return isNeutral(next) ? rest : { ...rest, adjust: next };
  };

/** "60 %". */
export function percentText(v: number): string {
  return `${Math.round(v)} %`;
}

/** "+0.5 EV", "0 EV", "−1.25 EV". */
export function exposureText(v: number): string {
  return `${signed(Number(v.toFixed(2)))} EV`;
}

/** "+20", "0", "−35". */
export function amountText(v: number): string {
  return signed(Math.round(v));
}

function signed(v: number): string {
  if (v === 0) return "0";
  return v > 0 ? `+${v}` : `−${Math.abs(v)}`;
}
