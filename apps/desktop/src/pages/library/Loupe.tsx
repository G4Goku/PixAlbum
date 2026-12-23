import type { PhotoColumns } from "@pixalbum/bindings";
import { usePhotos } from "../../store/photos";
import { Filmstrip } from "./Filmstrip";
import { InfoPanel } from "./InfoPanel";
import { FlagMark, labelColor, PhotoImage, Stars } from "./PhotoImage";

/**
 * One photo large. The grid thumbnail (already loaded) sits under the 2048 px preview, so
 * moving through photos never flashes empty.
 */
export function Loupe({ list }: { list: PhotoColumns }) {
  const focus = usePhotos((s) => s.selection.focus);
  const index = usePhotos((s) => s.index);
  const infoOpen = usePhotos((s) => s.infoOpen);
  const at = focus === null ? undefined : index.get(focus);

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="flex min-h-0 flex-1">
        {focus !== null && at !== undefined ? (
          <>
            <BigPhoto list={list} id={focus} at={at} />
            {infoOpen && <InfoPanel id={focus} />}
          </>
        ) : (
          <p className="m-auto text-dim text-sm">This photo is no longer in the list.</p>
        )}
      </div>
      <Filmstrip list={list} />
    </div>
  );
}

export function BigPhoto({
  list,
  id,
  at,
  compact = false,
}: {
  list: PhotoColumns;
  id: number;
  /** The photo's position in `list`. */
  at: number;
  /** Compare cells: smaller margins and marks. */
  compact?: boolean;
}) {
  const state = list.state[at] ?? 0;
  const color = labelColor(list.label[at] ?? 0);
  const inset = compact ? "inset-2" : "inset-5";
  return (
    <div className="relative min-w-0 flex-1 overflow-hidden">
      <div className={`absolute ${inset} bottom-9`}>
        <PhotoImage
          id={id}
          state={state}
          image="t"
          className="absolute inset-0 size-full object-contain"
        />
        <PhotoImage
          key={id}
          id={id}
          state={state}
          image="p"
          className="absolute inset-0 size-full object-contain"
        />
      </div>
      <div className="absolute inset-x-0 bottom-2 flex h-6 items-center justify-center gap-3">
        {color && (
          <span
            className="size-2.5 rounded-full"
            style={{ background: color }}
            aria-hidden="true"
          />
        )}
        <Stars rating={list.rating[at] ?? 0} />
        <FlagMark flag={list.flag[at] ?? 0} />
        <span className="text-dim text-xs tabular-nums">
          {(at + 1).toLocaleString("en-US")} / {list.ids.length.toLocaleString("en-US")}
        </span>
      </div>
    </div>
  );
}
