import { Flag, Star, X } from "lucide-react";
import { useState } from "react";
import { LABEL_COLORS, LABELS } from "../../lib/filter";
import { type CachedImage, pxaUrl } from "../../lib/pxa";
import { usePhotos } from "../../store/photos";

/**
 * One cached image of a photo. `state` (the photo's preview state) is part of the URL, so the
 * stand-in the app serves while a preview is being made is replaced as soon as it is ready.
 * Draws nothing when there is no image yet. An image that failed tries again when the photo's
 * images are made again (`remade`): the app does that when it finds its cached files deleted.
 */
export function PhotoImage({
  id,
  state,
  image,
  className,
}: {
  id: number;
  state: number;
  image: CachedImage;
  className?: string;
}) {
  const remade = usePhotos((s) => s.remade);
  const base = `${pxaUrl(image, id)}?s=${state}`;
  const [failed, setFailed] = useState<{ src: string; remade: number } | null>(null);
  const retry = failed?.src === base;
  if (retry && failed.remade === remade) return null;
  // A new address, so the browser asks again instead of reusing the failure.
  const src = retry ? `${base}&r=${remade}` : base;
  return (
    <img
      src={src}
      alt=""
      draggable={false}
      decoding="async"
      onError={() => setFailed({ src: base, remade })}
      className={className}
    />
  );
}

/** Colour of label code `label` (1 red … 5 purple), or null for none. */
export function labelColor(label: number): string | null {
  const name = LABELS[label - 1];
  return name ? LABEL_COLORS[name] : null;
}

export function Stars({ rating, className = "" }: { rating: number; className?: string }) {
  if (rating <= 0) return null;
  return (
    <span role="img" aria-label={`${rating} stars`} className={`flex gap-px ${className}`}>
      {Array.from({ length: rating }, (_, i) => (
        <Star
          // biome-ignore lint/suspicious/noArrayIndexKey: identical stars
          key={i}
          className="size-2.5 fill-gold text-gold"
          strokeWidth={0}
          aria-hidden="true"
        />
      ))}
    </span>
  );
}

export function FlagMark({ flag }: { flag: number }) {
  if (flag === 1) {
    return (
      <Flag role="img" aria-label="Pick" className="size-3.5 fill-ink text-ink" strokeWidth={1.5} />
    );
  }
  if (flag === -1) {
    return <X role="img" aria-label="Reject" className="size-4 text-ember" strokeWidth={2.5} />;
  }
  return null;
}
