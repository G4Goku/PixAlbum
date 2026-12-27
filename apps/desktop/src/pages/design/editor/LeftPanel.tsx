import type { Album_Serialize as Album, Element_Serialize as Element } from "@pixalbum/bindings";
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

const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`;

/**
 * Left of the canvas: the project's photos to place, ornaments to add, or the spread's layers.
 * Three names fill the row, so the counts are in the tabs' tooltips.
 */
export function LeftPanel({ album, elements }: { album: Album; elements: readonly Element[] }) {
  const tab = useLayers((s) => s.tab);
  const setTab = useLayers((s) => s.setTab);
  const photos = usePhotoList((s) => s.ids.length);
  const hint: Record<PanelTab, string> = {
    photos: plural(photos, "photo"),
    ornaments: "Mandalas, florals and film strips",
    layers: plural(elements.length, "element"),
  };
  const name = TABS.find((t) => t.tab === tab)?.name ?? "Photos";
  return (
    <aside aria-label={name} className="flex w-56 shrink-0 flex-col border-line border-r bg-canvas">
      <div role="tablist" aria-label="Show" className="flex justify-between px-3 pt-3">
        {TABS.map(({ tab: t, name }) => (
          <button
            key={t}
            type="button"
            role="tab"
            aria-selected={tab === t}
            title={hint[t]}
            onClick={() => setTab(t)}
            className="font-medium text-dim text-sm hover:text-mist aria-selected:text-ink"
          >
            {name}
          </button>
        ))}
      </div>
      {tab === "photos" && <PhotosPanel album={album} />}
      {tab === "ornaments" && <OrnamentsPanel />}
      {tab === "layers" && <LayersPanel elements={elements} />}
    </aside>
  );
}
