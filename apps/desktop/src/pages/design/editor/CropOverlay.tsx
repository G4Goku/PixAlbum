import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { cropOf, placement } from "../../../lib/editor/crop";
import { center, rectOf, rotationOf } from "../../../lib/editor/geometry";
import { isPhotoFrame } from "../../../lib/editor/photos";
import { toScreen, type View } from "../../../lib/editor/viewport";
import { pxaUrl } from "../../../lib/pxa";
import { useCrop } from "../../../store/crop";
import { aspectOf } from "../../../store/photoList";

const SELECT = "#F8B929";

/**
 * Crop mode over the canvas: the part of the photo outside its frame, faded, with the photo's
 * edge dashed and the frame's edge solid. The canvas draws the part inside the frame.
 */
export function CropOverlay({
  elements,
  view,
  size,
}: {
  elements: readonly Element[];
  view: View;
  size: { w: number; h: number };
}) {
  const id = useCrop((s) => s.frame);
  const frame = elements.find((e) => e.id === id);
  if (!frame || !isPhotoFrame(frame) || !frame.photo) return null;

  const r = rectOf(frame);
  const p = placement(aspectOf(frame.photo.id), r.w, r.h, cropOf(frame.crop));
  const [x, y] = toScreen(view, r.x, r.y);
  const z = view.zoom;
  const [cx, cy] = toScreen(view, center(r).x, center(r).y);
  const f = { x, y, w: r.w * z, h: r.h * z };
  const photo = { x: x + p.x * z, y: y + p.y * z, w: p.w * z, h: p.h * z };
  const outside =
    `M${photo.x},${photo.y}h${photo.w}v${photo.h}h${-photo.w}Z ` +
    `M${f.x},${f.y}h${f.w}v${f.h}h${-f.w}Z`;

  return (
    <>
      <svg
        aria-hidden="true"
        width={size.w}
        height={size.h}
        className="pointer-events-none absolute inset-0"
      >
        <defs>
          <clipPath id="crop-outside">
            <path d={outside} clipRule="evenodd" />
          </clipPath>
        </defs>
        <g transform={`rotate(${rotationOf(frame)} ${cx} ${cy})`}>
          <image
            href={pxaUrl("p", frame.photo.id)}
            x={photo.x}
            y={photo.y}
            width={photo.w}
            height={photo.h}
            preserveAspectRatio="none"
            opacity={0.4}
            clipPath="url(#crop-outside)"
          />
          <rect
            x={photo.x}
            y={photo.y}
            width={photo.w}
            height={photo.h}
            fill="none"
            stroke={SELECT}
            strokeDasharray="4 3"
          />
          <rect
            x={f.x}
            y={f.y}
            width={f.w}
            height={f.h}
            fill="none"
            stroke={SELECT}
            strokeWidth={1.5}
          />
        </g>
      </svg>
      <p className="-translate-x-1/2 pointer-events-none absolute top-3 left-1/2 whitespace-nowrap rounded-full border border-line bg-canvas/95 px-3 py-1.5 text-mist text-xs shadow-lg">
        Drag to move the photo, scroll to zoom. Enter or Esc when done.
      </p>
    </>
  );
}
