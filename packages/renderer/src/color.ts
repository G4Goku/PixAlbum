/** `#RRGGBB` colours; same rules as `crates/album-render/src/color.rs`. */

/** Parses `#RRGGBB` (already checked by album-doc); anything else is black. */
export function rgb(hex: string): [number, number, number] {
  const h = hex.startsWith("#") ? hex.slice(1) : hex;
  if (h.length !== 6) return [0, 0, 0];
  const byte = (i: number) => {
    const v = Number.parseInt(h.slice(i, i + 2), 16);
    return Number.isNaN(v) ? 0 : v;
  };
  return [byte(0), byte(2), byte(4)];
}

/** The colour as floats 0–1 with alpha `a`, in CanvasKit's Color4f order. */
export function rgba(hex: string, a = 1): [number, number, number, number] {
  const [r, g, b] = rgb(hex);
  return [r / 255, g / 255, b / 255, a];
}
