import type {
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

/** Right of the canvas: arrange the selection, or pick a layout for the spread. */
export function RightPanel({
  preset,
  spread,
  elements,
}: {
  preset: Preset;
  spread: Spread | undefined;
  elements: readonly Element[];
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
        <ArrangePanel preset={preset} spread={spread} elements={elements} />
      ) : (
        spread && <LayoutsPanel preset={preset} spread={spread} />
      )}
    </aside>
  );
}
