// The PixAlbum mark, traced from the owner's logo (same paths as brand/src/generate.mjs).
const GLYPH =
  "M106 339L106 166Q106 160.2 111.9 159.3L307.6 127.8C325 125 339.3 137.1 339.3 154.7L339.3 247C339.3 263.5 326 279.6 309.8 282.7L165.5 310.4Q159.5 311.6 159.5 305.5L159.5 297Q159.5 292.5 162.3 289.4L222.7 221.3Q228.7 214.6 235.4 220.6L276 256.6C290 271 313.3 273 313.3 250L313.3 172C313.3 162.1 305.4 155.6 295.7 157.6L157.4 185.5C148.8 187.3 141.7 195.9 141.7 204.7L141.7 314C141.7 330 125 343.5 107.3 344Q106 344.2 106 339Z";
export const FLAP =
  "M104 178L104 165Q104 159 109.5 156.4L248 92.6C257 88.5 270 95 270 106L270 112L112 158Z";

export function LogoMark({ className }: { className?: string }) {
  return (
    <svg viewBox="100 88 244 260" className={className} aria-hidden="true">
      <path d={FLAP} fill="var(--color-gold)" />
      <path d={GLYPH} fill="var(--color-ink)" />
      <circle cx="276.7" cy="207.7" r="18" fill="var(--color-ink)" />
    </svg>
  );
}

/** The gold page flap alone: marks the active step in the workflow rail. */
export function FlapMark({ className }: { className?: string }) {
  return (
    <svg viewBox="102 88 170 92" className={className} aria-hidden="true">
      <path d={FLAP} fill="var(--color-gold)" />
    </svg>
  );
}
