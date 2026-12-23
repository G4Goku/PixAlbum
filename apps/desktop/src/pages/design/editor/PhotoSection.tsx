import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { Crop, Expand, ImageOff, Shrink } from "lucide-react";
import { useState } from "react";
import { cropOf, fitZoom } from "../../../lib/editor/crop";
import { rectOf } from "../../../lib/editor/geometry";
import { isPhotoFrame, type PhotoElement } from "../../../lib/editor/photos";
import { endCrop, saveCrop, setCropZoom, startCrop, useCrop } from "../../../store/crop";
import { shownElements } from "../../../store/elements";
import { fillSelected, fitSelected, removeSelectedPhotos } from "../../../store/framePhotos";
import { aspectOf } from "../../../store/photoList";
import { PanelSection } from "./PanelSection";

/** The zoom slider's top, as a multiple of just filling the frame. */
const MAX_SLIDER_ZOOM = 5;

const BUTTON =
  "flex items-center justify-center gap-1.5 rounded-lg border border-line px-2 py-1.5 text-mist text-xs hover:bg-raised hover:text-ink disabled:cursor-not-allowed disabled:opacity-40 disabled:hover:bg-transparent";

/** For selected photo frames: fit, fill, crop, take the photo out, and zoom. */
export function PhotoSection({ chosen }: { chosen: readonly Element[] }) {
  const cropping = useCrop((s) => s.frame);
  const frames = chosen.filter(isPhotoFrame);
  if (frames.length === 0) return null;
  const filled = frames.filter((f) => f.photo && !f.locked);
  const one = frames.length === 1 ? (frames[0] as PhotoElement) : null;

  if (one && !one.photo) {
    return (
      <PanelSection title="Photo">
        <p className="text-dim text-xs">
          Drag a photo from the Photos panel onto this frame, or click one there.
        </p>
      </PanelSection>
    );
  }
  const inCrop = one !== null && cropping === one.id;
  return (
    <PanelSection title="Photo">
      <div className="grid grid-cols-2 gap-1">
        <button
          type="button"
          disabled={filled.length === 0}
          onClick={() => void fitSelected()}
          title="Show the whole photo"
          className={BUTTON}
        >
          <Shrink className="size-3.5" aria-hidden="true" />
          Fit
        </button>
        <button
          type="button"
          disabled={filled.length === 0}
          onClick={() => void fillSelected()}
          title="Fill the frame, centred"
          className={BUTTON}
        >
          <Expand className="size-3.5" aria-hidden="true" />
          Fill
        </button>
        <button
          type="button"
          disabled={!one?.photo || one.locked}
          aria-pressed={inCrop}
          onClick={() => (inCrop ? void endCrop() : one && startCrop(one.id))}
          title="Move and zoom the photo in its frame (double-click, or Enter)"
          className={`${BUTTON} ${inCrop ? "border-gold text-gold" : ""}`}
        >
          <Crop className="size-3.5" aria-hidden="true" />
          {inCrop ? "Done" : "Crop"}
        </button>
        <button
          type="button"
          disabled={filled.length === 0}
          onClick={() => void removeSelectedPhotos()}
          title="Empty the frame, keeping it"
          className={BUTTON}
        >
          <ImageOff className="size-3.5" aria-hidden="true" />
          Take out
        </button>
      </div>
      {one?.photo && !one.locked && <ZoomSlider frame={one} />}
    </PanelSection>
  );
}

function ZoomSlider({ frame }: { frame: PhotoElement }) {
  const [moving, setMoving] = useState<number | null>(null);
  const r = rectOf(frame);
  const least = Math.min(fitZoom(aspectOf(frame.photo?.id ?? 0), r.w, r.h), 1);
  const zoom = moving ?? cropOf(frame.crop).zoom;
  const end = () => {
    if (moving === null) return;
    setMoving(null);
    void saveCrop();
  };
  return (
    <label className="mt-3 block">
      <span className="flex justify-between text-sm">
        <span className="text-mist">Zoom</span>
        <span className="text-ink tabular-nums">{Math.round(zoom * 100)}%</span>
      </span>
      <input
        type="range"
        min={least}
        max={MAX_SLIDER_ZOOM}
        step={0.01}
        value={zoom}
        onChange={(e) => {
          const value = Number(e.target.value);
          const shown = shownElements().find((el) => el.id === frame.id);
          if (!shown || !isPhotoFrame(shown)) return;
          setMoving(value);
          setCropZoom(shown, value);
        }}
        onPointerUp={end}
        onKeyUp={end}
        onBlur={end}
        className="mt-1 w-full accent-gold"
      />
    </label>
  );
}
