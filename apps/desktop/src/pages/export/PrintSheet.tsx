import type { Album_Serialize as Album, ExportSettings } from "@pixalbum/bindings";
import { coverFile, filePixels, profileName, sampleNames } from "../../lib/exportSettings";
import { SpreadShape } from "../design/SpreadShape";

const SHAPE_HEIGHT = 112;

/**
 * What each print file will be: the sheet at its true proportions with its size marked like a
 * proof, the pixels at the chosen DPI, and the names of the first and last files.
 */
export function PrintSheet({
  album,
  settings,
  numbers,
}: {
  album: Album;
  settings: ExportSettings;
  /** The spread numbers exported, from 1. */
  numbers: readonly number[];
}) {
  const preset = album.preset;
  const pages = settings.split === "pages" && preset.pagesPerSpread === 2;
  const px = filePixels(preset, settings.dpi, settings.split);
  const aspect = px.height > 0 ? px.width / px.height : 1;
  const inches = (n: number) => (n / settings.dpi).toFixed(1);
  const count = numbers.length * (pages ? 2 : 1);
  const pdf = settings.format.kind === "pdf";
  const names = sampleNames(settings, album.name, preset.pagesPerSpread, numbers);
  const n = new Intl.NumberFormat();
  const cover = settings.cover ? coverFile(settings, album) : null;
  const height = aspect > 3.2 ? Math.round(SHAPE_HEIGHT * (3.2 / aspect)) : SHAPE_HEIGHT;

  return (
    <figure aria-label="Each print file" className="m-0">
      <div className="inline-grid grid-cols-[auto_auto] grid-rows-[auto_auto] gap-x-3 gap-y-2">
        <Measure label={`${inches(px.width)} in`} />
        <span />
        <SpreadShape aspect={aspect} pages={pages ? 1 : preset.pagesPerSpread} height={height} />
        <Measure label={`${inches(px.height)} in`} upright />
      </div>
      <figcaption className="mt-5">
        <p className="font-medium text-[1.3125rem] tabular-nums tracking-[-0.01em]">
          {n.format(px.width)} × {n.format(px.height)} px
        </p>
        <p className="mt-1 text-mist text-sm">
          {pages ? "Each page" : "Each spread"}, with {preset.bleedMm ?? 0} mm bleed, at{" "}
          {n.format(settings.dpi)} DPI in {profileName(settings.profile)}
        </p>
        {names && (
          <p className="mt-1 text-dim text-sm">
            {pdf
              ? `${count === 1 ? "1 page" : `${n.format(count)} pages`} in one PDF/X-4 file: ${names.first}`
              : count === 1
                ? `1 file: ${names.first}`
                : `${n.format(count)} files, ${names.first} to ${names.last}`}
            {settings.zip && ", and a zip of them all"}
          </p>
        )}
        {cover && (
          <p className="mt-1 text-dim text-sm tabular-nums">
            And the cover, {n.format(cover.width)} × {n.format(cover.height)} px with its wrap:{" "}
            {cover.name}
          </p>
        )}
      </figcaption>
    </figure>
  );
}

/** A dimension line with end ticks and its length, along the top or up the side. */
function Measure({ label, upright = false }: { label: string; upright?: boolean }) {
  return upright ? (
    <div className="flex items-stretch gap-1.5">
      <div className="relative w-2 border-mist/45 border-y">
        <div className="absolute inset-y-0 left-1/2 border-mist/45 border-l" />
      </div>
      <span className="self-center text-dim text-xs tabular-nums [writing-mode:vertical-rl]">
        {label}
      </span>
    </div>
  ) : (
    <div className="flex flex-col gap-1">
      <span className="text-center text-dim text-xs tabular-nums">{label}</span>
      <div className="relative h-2 border-mist/45 border-x">
        <div className="absolute inset-x-0 top-1/2 border-mist/45 border-t" />
      </div>
    </div>
  );
}
