import type {
  AlbumView_Serialize as AlbumView,
  Element_Serialize as Element,
  Preset_Serialize as Preset,
  Spread_Serialize as Spread,
} from "@pixalbum/bindings";
import { type RightTab, useLayouts } from "../../../store/layouts";
import { ArrangePanel } from "./ArrangePanel";
import { LayoutsPanel } from "./LayoutsPanel";

const TABS: { tab: RightTab; name: string }[] = [
  { tab: "arrange", name: "Arrange" },
  { tab: "layouts", name: "Layouts" },
];

/**
 * Right of the canvas: arrange the selection, or pick a layout for the spread. On the cover
 * (`cover` is the album then) the Arrange tab starts with the cover's sizes, and there are no layouts.
 */
export function RightPanel({
  preset,
  spread,
  elements,
  cover,
}: {
  preset: Preset;
  spread: Spread | undefined;
  elements: readonly Element[];
  cover: AlbumView | null;
}) {
  const tab = useLayouts((s) => s.tab);
  const setTab = useLayouts((s) => s.setTab);
  return (
    <aside
      aria-label={tab === "arrange" ? "Arrange" : "Layouts"}
      className="flex w-60 shrink-0 flex-col border-line border-l bg-canvas"
    >
      <div role="tablist" aria-label="Show" className="flex gap-4 px-4 pt-3">
        {TABS.map(({ tab: t, name }) => (
          <button
            key={t}
            type="button"
            role="tab"
            aria-selected={tab === t}
            onClick={() => setTab(t)}
            className="font-medium text-dim text-sm hover:text-mist aria-selected:text-ink"
          >
            {name}
          </button>
        ))}
      </div>
      {tab === "arrange" ? (
        <ArrangePanel preset={preset} spread={spread} elements={elements} cover={cover} />
      ) : cover ? (
        <p className="p-4 text-mist text-sm">Layouts are for spreads, not the cover.</p>
      ) : (
        spread && <LayoutsPanel preset={preset} spread={spread} />
      )}
    </aside>
  );
}
