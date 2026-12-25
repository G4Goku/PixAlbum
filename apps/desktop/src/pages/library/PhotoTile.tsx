import { FileX } from "lucide-react";
import { memo } from "react";
import { fitBox } from "../../lib/grid";
import { CheckMarks, FlagMark, labelColor, PhotoImage, Stars } from "./PhotoImage";

export interface TileProps {
  id: number;
  aspect: number;
  rating: number;
  flag: number;
  label: number;
  state: number;
  /** The file cannot be found. */
  missing: boolean;
  /** The photo checks, shown on the Cull page; null hides them. */
  checks: { score: number; issues: number; best: boolean } | null;
  /** Cell edge in px. */
  cell: number;
  selected: boolean;
  focused: boolean;
  onPress: (id: number, e: React.MouseEvent) => void;
  onOpen: (id: number) => void;
}

const INSET = 8;
const MARKS = 10;

/** One grid cell: the thumbnail fitted in a square, with its label, stars and flag. */
export const PhotoTile = memo(function PhotoTile(p: TileProps) {
  const showMarks = p.cell >= 110;
  // Upright photos leave a strip at the top and bottom for the label, stars and flag.
  const box = showMarks
    ? fitBox(p.aspect, p.cell - INSET * 2, p.cell - (INSET + MARKS) * 2)
    : fitBox(p.aspect, p.cell - INSET * 2);
  const color = labelColor(p.label);
  const ring = p.focused
    ? "outline-2 outline-gold"
    : p.selected
      ? "outline-1 outline-gold/45"
      : "outline-1 outline-transparent";

  return (
    <div
      id={`photo-${p.id}`}
      role="option"
      tabIndex={-1}
      aria-selected={p.selected}
      onMouseDown={(e) => {
        if (e.button === 0) p.onPress(p.id, e);
      }}
      onDoubleClick={() => p.onOpen(p.id)}
      style={{ width: p.cell, height: p.cell }}
      className={`relative flex shrink-0 items-center justify-center rounded-md -outline-offset-1 ${ring} ${
        p.selected ? "bg-raised" : "bg-panel hover:bg-[#242325]"
      }`}
    >
      <div
        style={box}
        className={`relative overflow-hidden rounded-[2px] bg-line/40 ${p.flag === -1 ? "opacity-40" : ""}`}
      >
        <PhotoImage
          id={p.id}
          state={p.state}
          image="t"
          className="absolute inset-0 size-full object-contain"
        />
      </div>
      {color && (
        <span
          className="absolute top-1.5 left-1.5 size-2.5 rounded-full ring-1 ring-black/40"
          style={{ background: color }}
          role="img"
          aria-label="Colour label"
        />
      )}
      {showMarks && (
        <>
          <span className="absolute top-1 right-1.5">
            <FlagMark flag={p.flag} />
          </span>
          <Stars rating={p.rating} className="absolute bottom-1.5 left-2" />
          {p.checks && !p.missing && <CheckMarks {...p.checks} />}
        </>
      )}
      {p.missing && (
        <FileX
          className="absolute right-1.5 bottom-1.5 size-3.5 text-ember"
          role="img"
          aria-label="File missing"
        />
      )}
    </div>
  );
});
