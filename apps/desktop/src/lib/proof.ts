/**
 * Soft-proofing in the editor: what width to ask the app for, and what the proof bar says.
 * The proof itself is drawn by the export's renderer (`commands.spreadProof`).
 */

/** Widths the app draws, in pixels (as `commands/proof.rs`). */
export const MIN_PROOF_WIDTH = 256;
export const MAX_PROOF_WIDTH = 3000;
/** Widths step by this much, so zooming a little doesn't draw the proof again. */
const STEP = 256;

/** The proof's width for a spread drawn `cssWidth` CSS pixels wide on a `dpr` screen. */
export function proofWidth(cssWidth: number, dpr: number): number {
  const px = Math.ceil((cssWidth * dpr) / STEP) * STEP;
  return Math.min(MAX_PROOF_WIDTH, Math.max(MIN_PROOF_WIDTH, px));
}

/** "Every colour on this spread prints as shown." or "3.2 % of this spread can't print as shown." */
export function gamutText(share: number, cover: boolean): string {
  const what = cover ? "the cover" : "this spread";
  if (share <= 0) return `Every colour on ${what} prints as shown.`;
  const pct = share * 100;
  const shown = pct < 0.1 ? "Under 0.1" : pct.toFixed(1);
  return `${shown} % of ${what} can't print as shown.`;
}

/** The note for one of PixAlbum's own spaces, which hold every colour the screen shows. */
export const BUILTIN_NOTE = "For a real proof, choose the lab's profile on the Export page.";
