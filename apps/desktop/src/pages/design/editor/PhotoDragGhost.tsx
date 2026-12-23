import { pxaUrl } from "../../../lib/pxa";
import { usePhotoDrag } from "../../../store/photoDrag";

/** The photo being dragged, following the pointer. */
export function PhotoDragGhost() {
  const drag = usePhotoDrag((s) => s.drag);
  if (!drag) return null;
  return (
    <img
      src={pxaUrl("t", drag.photo)}
      alt=""
      draggable={false}
      className="pointer-events-none fixed z-50 w-24 rounded-md shadow-xl ring-2 ring-gold"
      style={{ left: drag.x + 12, top: drag.y + 12, opacity: drag.over === null ? 0.85 : 0.6 }}
    />
  );
}
