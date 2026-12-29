import { Trash2 } from "lucide-react";
import { useEffect } from "react";
import { inApp } from "../lib/app";
import { cssFamily, loadCssFonts, sampleFile } from "../lib/editor/fonts";
import { stylesText } from "../lib/ownFonts";
import { useFonts } from "../store/fonts";

/** The user's own fonts: listed each in its own face, added from files and removed. */
export function FontsSetting({ open }: { open: boolean }) {
  const { own, busy, note, load, add, remove } = useFonts();

  useEffect(() => {
    if (open) void load();
  }, [open, load]);
  useEffect(() => {
    if (!open) return;
    void loadCssFonts(own.map((f) => sampleFile(f.family)).filter((f) => f !== undefined));
  }, [open, own]);

  return (
    <section aria-labelledby="fonts-title">
      <h3 id="fonts-title" className="font-medium text-sm">
        Your fonts
      </h3>
      <p className="mt-0.5 text-dim text-xs">
        Add .ttf or .otf files to use them in every project. A project keeps a copy of the fonts its
        albums use, so check that a font's licence allows it before you share the project.
      </p>
      {own.length > 0 && (
        <ul className="mt-2 max-h-56 overflow-y-auto rounded-lg border border-line bg-canvas/60 p-1">
          {own.map((f) => (
            <li key={f.family} className="flex items-center gap-2 rounded-md py-1 pr-1 pl-2">
              <span className="min-w-0 flex-1">
                <span className="block truncate" style={{ fontFamily: cssFamily(f.family) }}>
                  {f.family}
                </span>
                <span className="block truncate text-dim text-xs">
                  {stylesText(f)}
                  {!f.inApp && ", in this project only"}
                </span>
              </span>
              <button
                type="button"
                disabled={busy}
                onClick={() => void remove(f.family)}
                aria-label={`Remove the font ${f.family}`}
                title="Remove"
                className="rounded-md p-1.5 text-dim hover:bg-line/60 hover:text-ink disabled:opacity-40"
              >
                <Trash2 className="size-4" aria-hidden="true" />
              </button>
            </li>
          ))}
        </ul>
      )}
      <button
        type="button"
        disabled={!inApp || busy}
        onClick={() => void add()}
        className="mt-3 rounded-lg border border-line px-3.5 py-1.5 text-mist text-sm hover:bg-line/50 hover:text-ink disabled:opacity-40"
      >
        Add fonts…
      </button>
      {note && (
        <p role="status" className="mt-2 text-mist text-xs">
          {note}
        </p>
      )}
    </section>
  );
}
