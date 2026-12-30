import { ChevronDown, ChevronLeft, ChevronRight, ChevronUp } from "lucide-react";
import { type Panel, usePanels, useShownPanels } from "../../../store/panels";

const SIDES = {
  left: {
    name: "photos and layers",
    place: "top-1/2 left-0 h-14 w-3.5 -translate-y-1/2 rounded-r-md border-l-0",
    Hide: ChevronLeft,
    Show: ChevronRight,
  },
  right: {
    name: "arrange and layouts",
    place: "top-1/2 right-0 h-14 w-3.5 -translate-y-1/2 rounded-l-md border-r-0",
    Hide: ChevronRight,
    Show: ChevronLeft,
  },
  strip: {
    name: "the spread strip",
    place: "bottom-0 left-1/2 h-3.5 w-14 -translate-x-1/2 rounded-t-md border-b-0",
    Hide: ChevronDown,
    Show: ChevronUp,
  },
} as const;

/** The small arrow at an edge of the canvas that hides or shows the panel beside it. */
export function PanelHandle({ panel }: { panel: Panel }) {
  const shown = useShownPanels()[panel];
  const toggle = usePanels((s) => s.toggle);
  const { name, place, Hide, Show } = SIDES[panel];
  const Icon = shown ? Hide : Show;
  const label = `${shown ? "Hide" : "Show"} ${name}`;
  return (
    <button
      type="button"
      aria-expanded={shown}
      aria-label={label}
      title={`${label} (Tab: all panels)`}
      onClick={(e) => {
        toggle(panel);
        // After a mouse click the keyboard goes back to the spread, with no focus ring here.
        if (e.detail > 0) e.currentTarget.blur();
      }}
      className={`absolute z-10 flex items-center justify-center border border-line bg-raised text-mist hover:bg-line hover:text-ink ${place}`}
    >
      <Icon className="size-3 shrink-0" aria-hidden="true" />
    </button>
  );
}
