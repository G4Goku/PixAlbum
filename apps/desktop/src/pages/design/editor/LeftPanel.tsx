import type { Album_Serialize as Album, Element_Serialize as Element } from "@pixalbum/bindings";
import { ORNAMENTS } from "@pixalbum/renderer";
import { type PanelTab, useLayers } from "../../../store/layers";
import { usePhotoList } from "../../../store/photoList";
import { LayersPanel } from "./LayersPanel";
import { OrnamentsPanel } from "./OrnamentsPanel";
import { PhotosPanel } from "./PhotosPanel";

const TABS: { tab: PanelTab; name: string }[] = [
  { tab: "photos", name: "Photos" },
  { tab: "ornaments", name: "Ornaments" },
  { tab: "layers", name: "Layers" },
];

/** Left of the canvas: the project's photos to place, ornaments to add, or the spread's layers. */
export function LeftPanel({ album, elements }: { album: Album; elements: readonly Element[] }) {
  const tab = useLayers((s) => s.tab);
  const setTab = useLayers((s) => s.setTab);
  const photos = usePhotoList((s) => s.ids.length);
  const count: Record<PanelTab, number> = {
    photos,
    ornaments: ORNAMENTS.ornaments.length,
    layers: elements.length,
  };
  const name = TABS.find((t) => t.tab === tab)?.name ?? "Photos";
  return (
    <aside aria-label={name} className="flex w-52 shrink-0 flex-col border-line border-r bg-canvas">
      <div role="tablist" aria-label="Show" className="flex gap-3 px-3 pt-3">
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
      {tab === "photos" && <PhotosPanel album={album} />}
      {tab === "ornaments" && <OrnamentsPanel />}
      {tab === "layers" && <LayersPanel elements={elements} />}
    </aside>
  );
}
