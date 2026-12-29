import type { LayoutItem_Serialize as LayoutItem } from "@pixalbum/bindings";
import { X } from "lucide-react";
import { Fragment } from "react";
import type { Card, CardFrame, Percent } from "../../../lib/layouts";
import { cardText, designText } from "../../../lib/layouts";
import { pxaUrl } from "../../../lib/pxa";

const at = (p: Percent) => ({
  left: `${p.left}%`,
  top: `${p.top}%`,
  width: `${p.width}%`,
  height: `${p.height}%`,
});

/** A length given as a percentage of the card's height. */
const tall = (v: number) => `${v}cqh`;

function Frame({ frame: f, className }: { frame: CardFrame; className: string }) {
  const look = f.shown;
  return (
    <div
      style={{
        ...at(f.box),
        ...(look && {
          opacity: look.opacity,
          borderRadius: look.radius,
          maskImage: look.mask,
          maskComposite: "intersect",
          clipPath: look.clip,
          filter: look.mono ? "grayscale(1)" : undefined,
        }),
      }}
      className={`absolute overflow-hidden ${className}`}
    >
      {f.photo !== null && (
        <img
          src={pxaUrl("t", f.photo)}
          alt=""
          draggable={false}
          loading="lazy"
          style={at(f.image)}
          className="absolute max-w-none"
        />
      )}
      {look !== null && look.edge > 0 && (
        <div
          style={{ borderWidth: tall(look.edge), borderRadius: look.radius }}
          className="absolute inset-0 border-white border-solid"
        />
      )}
    </div>
  );
}

/** A design's blocks, line boxes and sample words that lie over `over` of its frames. */
function Decor({ card, over }: { card: Card; over: number }) {
  return card.decor
    .filter((d) => d.over === over)
    .map((d, i) => (
      <div
        // biome-ignore lint/suspicious/noArrayIndexKey: a card never reorders its decorations.
        key={i}
        style={{
          ...at(d.box),
          opacity: d.opacity,
          backgroundColor: d.fill,
          borderRadius: d.radius,
          maskImage: d.mask,
          maskComposite: "intersect",
          ...(d.line && { border: `max(1px, ${tall(d.line.width)}) solid ${d.line.color}` }),
          ...(d.words && {
            color: d.words.color,
            fontFamily: d.words.font,
            fontSize: tall(d.words.size),
            lineHeight: 1.2,
            textAlign: d.words.align as "left" | "center" | "right",
            transform: d.words.turn ? `rotate(${d.words.turn}deg)` : undefined,
          }),
        }}
        className="absolute whitespace-nowrap"
      >
        {d.words?.text}
      </div>
    ));
}

/** One suggested layout or album design: the trimmed spread with its frames and photos, and what it costs. */
export function LayoutCard({
  item,
  card,
  current,
  busy,
  design,
  onApply,
  onRemove,
}: {
  item: LayoutItem;
  card: Card;
  current: boolean;
  busy: boolean;
  /** An album design: its words say how many photos it holds. */
  design?: boolean;
  onApply: () => void;
  onRemove?: () => void;
}) {
  const text = design ? designText(item) : cardText(item);
  const name = design ? "design" : item.saved ? "saved layout" : "layout";
  // A design's photos touch or overlap: each gets an edge, or they would merge into one block.
  const edge = design ? "outline-1 outline-canvas -outline-offset-1" : "";
  const empty = design ? "bg-dim" : "bg-line/70";
  return (
    <div className="group relative">
      <button
        type="button"
        disabled={busy}
        onClick={onApply}
        aria-label={`Use this ${name}${current ? " (in use)" : ""}: ${text}`}
        aria-current={current || undefined}
        title={design ? text : `${text}. Scores ${item.score} of 100.`}
        className={`w-full rounded-md p-1 text-left hover:bg-raised disabled:cursor-wait ${current ? "bg-raised" : ""}`}
      >
        <div
          style={{
            aspectRatio: card.aspect,
            containerType: "size",
            backgroundColor: card.page ?? undefined,
          }}
          className={`relative w-full overflow-hidden rounded-sm bg-panel outline-1 ${current ? "outline-gold" : "outline-line"}`}
        >
          {card.frames.map((f, i) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: frames have no ids until placed, and a card never reorders them.
            <Fragment key={i}>
              <Decor card={card} over={i} />
              <Frame frame={f} className={`${f.photo === null ? empty : "bg-raised"} ${edge}`} />
            </Fragment>
          ))}
          <Decor card={card} over={card.frames.length} />
          {card.fold !== null && (
            <div
              style={{ left: `${card.fold}%` }}
              className="absolute inset-y-0 w-px bg-canvas/60"
              aria-hidden="true"
            />
          )}
        </div>
        <p className="mt-1 line-clamp-2 text-dim text-xs leading-snug">{text}</p>
      </button>
      {onRemove && (
        <button
          type="button"
          disabled={busy}
          onClick={onRemove}
          aria-label="Remove this saved layout"
          title="Remove this saved layout"
          className="absolute top-2 right-2 rounded bg-canvas/80 p-0.5 text-mist opacity-0 hover:text-ink focus-visible:opacity-100 group-hover:opacity-100"
        >
          <X className="size-3.5" aria-hidden="true" />
        </button>
      )}
    </div>
  );
}
