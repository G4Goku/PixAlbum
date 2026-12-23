import { type MouseEvent, type PointerEvent, type RefObject, useEffect, useRef } from "react";
import { type Crop, cropOf, panCrop } from "../../../lib/editor/crop";
import { type Pt, rotateAbout, rotationOf } from "../../../lib/editor/geometry";
import { hits } from "../../../lib/editor/hit";
import { frameAt, type PhotoElement } from "../../../lib/editor/photos";
import { toMm, type View } from "../../../lib/editor/viewport";
import {
  cancelCrop,
  cropGeometry,
  croppedFrame,
  endCrop,
  saveCrop,
  showCrop,
  startCrop,
  useCrop,
} from "../../../store/crop";
import { shownElements, useElements } from "../../../store/elements";

/** How close the pointer must be to pick a frame, in CSS pixels. */
const HIT_PX = 4;

/**
 * Crop mode on the canvas: double-click a photo to start, drag inside the frame to move the
 * photo, press outside the frame to finish. Each handler returns true when crop mode used the
 * event, so the canvas's own handling is skipped.
 */
export function useCropPointer(area: RefObject<HTMLDivElement | null>, view: View) {
  const latest = useRef(view);
  latest.current = view;
  const drag = useRef<{ start: Pt; crop: Crop; frame: PhotoElement } | null>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || !drag.current) return;
      e.preventDefault();
      e.stopPropagation();
      drag.current = null;
      cancelCrop();
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, []);

  const at = (e: MouseEvent): Pt => {
    const r = area.current?.getBoundingClientRect();
    const [x, y] = toMm(latest.current, e.clientX - (r?.left ?? 0), e.clientY - (r?.top ?? 0));
    return { x, y };
  };
  const cropping = () => useCrop.getState().frame !== null;

  return {
    onDoubleClick: (e: MouseEvent<HTMLDivElement>) => {
      if (useElements.getState().tool !== "select") return;
      const frame = frameAt(shownElements(), at(e), HIT_PX / latest.current.zoom);
      if (frame?.photo) startCrop(frame.id);
    },
    onPointerDown: (e: PointerEvent<HTMLDivElement>): boolean => {
      if (!cropping() || e.button !== 0) return false;
      const frame = croppedFrame();
      const p = at(e);
      if (!frame || frame.locked || !hits(frame, p, 0)) {
        void endCrop();
        return false;
      }
      e.currentTarget.setPointerCapture(e.pointerId);
      drag.current = { start: p, crop: cropOf(frame.crop), frame };
      return true;
    },
    onPointerMove: (e: PointerEvent<HTMLDivElement>): boolean => {
      const d = drag.current;
      if (!d) return cropping();
      const p = at(e);
      // The drag in the frame's own directions, so a turned frame pans the way it points.
      const local = rotateAbout(
        { x: p.x - d.start.x, y: p.y - d.start.y },
        { x: 0, y: 0 },
        -rotationOf(d.frame),
      );
      const { aspect, w, h } = cropGeometry(d.frame);
      showCrop(d.frame, panCrop(d.crop, aspect, w, h, local.x, local.y), "Cropped the photo");
      return true;
    },
    onPointerUp: (): boolean => {
      if (!drag.current) return cropping();
      drag.current = null;
      void saveCrop();
      return true;
    },
    onPointerCancel: (): boolean => {
      if (!drag.current) return cropping();
      drag.current = null;
      cancelCrop();
      return true;
    },
  };
}
