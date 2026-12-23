import type { Album_Serialize as Album, Element_Serialize as Element } from "@pixalbum/bindings";
import { type PanelTab, useLayers } from "../../../store/layers";
import { usePhotoList } from "../../../store/photoList";
import { LayersPanel } from "./LayersPanel";
import { PhotosPanel } from "./PhotosPanel";

const TABS: { tab: PanelTab; name: string }[] = [
  { tab: "photos", name: "Photos" },
  { tab: "layers", name: "Layers" },
];

/** Left of the canvas: the project's photos to place, or the open spread's layers. */
export function LeftPanel({ album, elements }: { album: Album; elements: readonly Element[] }) {
  const tab = useLayers((s) => s.tab);
  const setTab = useLayers((s) => s.setTab);
  const photos = usePhotoList((s) => s.ids.length);
  const count: Record<PanelTab, number> = { photos, layers: elements.length };
  return (
    <aside
      aria-label={tab === "photos" ? "Photos" : "Layers"}
      className="flex w-52 shrink-0 flex-col border-line border-r bg-canvas"
    >
      <div role="tablist" aria-label="Show" className="flex gap-4 px-3 pt-3">
        {TABS.map(({ tab: t, name }) => (
          <button
            key={t}
            type="button"
            role="tab"
            aria-selected={tab === t}
            onClick={() => setTab(t)}
            className="flex items-baseline gap-1.5 font-medium text-dim text-sm hover:text-mist aria-selected:text-ink"
          >
            {name}
            <span className="font-normal text-dim text-xs tabular-nums">{count[t]}</span>
          </button>
        ))}
      </div>
      {tab === "photos" ? <PhotosPanel album={album} /> : <LayersPanel elements={elements} />}
    </aside>
  );
}
