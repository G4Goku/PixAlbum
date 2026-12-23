import type { PhotoColumns } from "@pixalbum/bindings";
import { usePhotos } from "../../store/photos";
import { BigPhoto } from "./Loupe";

// Four photos sit 2 × 2: four landscape photos in one row would be too small.
const LAYOUTS: Record<number, string> = {
  2: "grid-cols-2",
  3: "grid-cols-3",
  4: "grid-cols-2 grid-rows-2",
};

/** Two to four photos side by side. Click one to put the keyboard on it; double-click opens it. */
export function Compare({ list }: { list: PhotoColumns }) {
  const compare = usePhotos((s) => s.compare);
  const focus = usePhotos((s) => s.selection.focus);
  const index = usePhotos((s) => s.index);
  const shown = compare.filter((id) => index.has(id));

  if (shown.length < 2) {
    return (
      <p className="m-auto max-w-sm text-center text-dim text-sm">
        Select two to four photos, then press C to compare them.
      </p>
    );
  }
  const grid = LAYOUTS[shown.length] ?? LAYOUTS[4];

  return (
    <div className={`grid min-h-0 flex-1 gap-1.5 px-4 pb-4 ${grid}`}>
      {shown.map((id) => (
        // biome-ignore lint/a11y/useSemanticElements: a pane holding a photo, chosen by click
        <div
          key={id}
          role="button"
          tabIndex={-1}
          aria-pressed={focus === id}
          onMouseDown={(e) => {
            if (e.button === 0) usePhotos.getState().focusInCompare(id);
          }}
          onDoubleClick={() => usePhotos.getState().setView("loupe")}
          className={`flex min-h-0 min-w-0 rounded-md bg-panel ${
            focus === id ? "outline-2 outline-gold -outline-offset-2" : ""
          }`}
        >
          <BigPhoto list={list} id={id} at={index.get(id) as number} compact />
        </div>
      ))}
    </div>
  );
}
