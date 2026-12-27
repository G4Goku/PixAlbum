import type { ExportSettings, FileKind, ProfileChoice } from "@pixalbum/bindings";
import { useEffect, useState } from "react";
import { Choice, Field, Section } from "../../components/Choice";
import {
  parseRange,
  profileName,
  rangeText,
  spreadNumbers,
  withKind,
} from "../../lib/exportSettings";
import { useExport } from "../../store/exportPage";

const input =
  "w-full rounded-lg border border-line bg-canvas px-2.5 py-1 text-ink text-sm outline-none focus:border-gold/70 disabled:opacity-40";
const link = "text-gold text-sm hover:text-sunbeam disabled:opacity-40";

type Profile = ProfileChoice["kind"];
const PROFILES: { value: Profile; label: string; title: string }[] = [
  { value: "srgb", label: "sRGB", title: "What most labs expect" },
  { value: "adobeRgb", label: "Adobe RGB", title: "Adobe RGB (1998), for labs that ask for it" },
  { value: "displayP3", label: "P3", title: "Display P3" },
  { value: "icc", label: "Lab file", title: "The lab's own ICC profile" },
];

/** The export settings of the open album. Each change saves and checks the album again. */
export function ExportForm({
  spreadIds,
  pagesPerSpread,
  hasCover,
  designSelection,
}: {
  spreadIds: readonly number[];
  pagesPerSpread: number;
  /** The album has a cover, which can go out as one more file. */
  hasCover: boolean;
  /** Spreads selected on the Design page. */
  designSelection: readonly number[];
}) {
  const settings = useExport((s) => s.settings);
  const change = useExport((s) => s.change);
  if (!settings) return null;
  return (
    <div className="max-w-[25rem]">
      <FileSection format={settings.format} onChange={(format) => change({ format })} />
      <ColourSection settings={settings} />
      <Section title="Files">
        {pagesPerSpread === 2 && (
          <Choice
            label="One file per"
            value={settings.split}
            options={[
              { value: "spreads", label: "Spread" },
              { value: "pages", label: "Page", title: "Cut at the fold, with no bleed there" },
            ]}
            onChange={(split) => change({ split })}
          />
        )}
        <Field label="Names">
          <input
            aria-label="File names"
            value={settings.naming}
            spellCheck={false}
            onChange={(e) => change({ naming: e.target.value })}
            className={input}
          />
        </Field>
        <p className="pb-1.5 pl-[8.75rem] text-dim text-xs">
          {"{album}"}, {"{spread:02}"} and {"{page}"} fill in.
          {settings.format.kind === "pdf" && (
            <>
              {" "}
              They name the page files kept in <span className="whitespace-nowrap">pdf-pages</span>.
            </>
          )}
        </p>
        <label className="flex items-center gap-2 py-1.5 pl-[8.75rem] text-mist text-sm">
          <input
            type="checkbox"
            checked={settings.zip}
            onChange={(e) => change({ zip: e.target.checked })}
            className="size-4 accent-gold"
          />
          Also put every file in one zip
        </label>
        {hasCover && (
          <label className="flex items-center gap-2 py-1.5 pl-[8.75rem] text-mist text-sm">
            <input
              type="checkbox"
              checked={settings.cover}
              onChange={(e) => change({ cover: e.target.checked })}
              className="size-4 accent-gold"
            />
            Export the cover too
          </label>
        )}
      </Section>
      <SpreadsSection
        key={spreadIds.join(",")}
        chosen={settings.spreads}
        spreadIds={spreadIds}
        designSelection={designSelection}
      />
      <FolderSection />
    </div>
  );
}

function FileSection({
  format,
  onChange,
}: {
  format: FileKind;
  onChange: (format: FileKind) => void;
}) {
  return (
    <Section title="File">
      <Choice
        label="Type"
        value={format.kind}
        options={[
          { value: "jpeg", label: "JPEG" },
          { value: "tiff", label: "TIFF" },
          { value: "png", label: "PNG" },
          {
            value: "pdf",
            label: "PDF/X-4",
            title: "One print PDF for the album, with trim and bleed boxes",
          },
        ]}
        onChange={(kind) => onChange(withKind(format, kind))}
      />
      {format.kind === "jpeg" || format.kind === "pdf" ? (
        <Field label="Quality">
          <span className="flex items-center gap-3">
            <input
              type="range"
              aria-label="JPEG quality"
              min={80}
              max={100}
              value={format.quality}
              onChange={(e) => onChange({ ...format, quality: Number(e.target.value) })}
              className="flex-1 accent-gold"
            />
            <span className="w-8 text-right text-mist text-sm tabular-nums">{format.quality}</span>
          </span>
        </Field>
      ) : (
        <Choice
          label="Bit depth"
          value={format.bits}
          options={[
            { value: 8, label: "8-bit" },
            { value: 16, label: "16-bit", title: "Smoother gradients, files twice the size" },
          ]}
          onChange={(bits) => onChange({ ...format, bits })}
        />
      )}
      {format.kind === "tiff" && (
        <Choice
          label="Compression"
          value={format.compression}
          options={[
            { value: "lzw", label: "LZW" },
            { value: "deflate", label: "Deflate" },
            { value: "none", label: "None" },
          ]}
          onChange={(compression) => onChange({ ...format, compression })}
        />
      )}
    </Section>
  );
}

function ColourSection({ settings }: { settings: ExportSettings }) {
  const change = useExport((s) => s.change);
  const chooseProfile = useExport((s) => s.chooseProfile);
  const lab = settings.profile.kind === "icc";
  const pick = (kind: Profile) => {
    if (kind === "icc") void chooseProfile();
    else change({ profile: { kind } as ProfileChoice });
  };
  return (
    <Section title="Colour">
      <Choice label="Profile" value={settings.profile.kind} options={PROFILES} onChange={pick} />
      {lab && (
        <>
          <Field label="Lab file">
            <span className="flex min-w-0 items-center gap-3">
              <span className="truncate text-mist text-sm" title={profilePath(settings.profile)}>
                {profileName(settings.profile)}
              </span>
              <button type="button" onClick={() => void chooseProfile()} className={link}>
                Change…
              </button>
            </span>
          </Field>
          <Choice
            label="Intent"
            value={settings.intent}
            options={[
              { value: "relative", label: "Relative", title: "In-gamut colours stay exact" },
              { value: "perceptual", label: "Perceptual", title: "The whole image fits the gamut" },
            ]}
            onChange={(intent) => change({ intent })}
          />
        </>
      )}
      <DpiField dpi={settings.dpi} onChange={(dpi) => change({ dpi })} />
    </Section>
  );
}

const profilePath = (p: ProfileChoice) => (p.kind === "icc" ? p.path : undefined);

/** Resolution, typed freely; only whole numbers from 72 to 1,200 are kept. */
function DpiField({ dpi, onChange }: { dpi: number; onChange: (dpi: number) => void }) {
  const [text, setText] = useState(String(dpi));
  useEffect(() => setText(String(dpi)), [dpi]);
  const n = Number(text);
  const ok = /^\d+$/.test(text) && n >= 72 && n <= 1200;
  return (
    <>
      <Field label="Resolution">
        <span className="flex items-center gap-2">
          <input
            aria-label="Resolution in DPI"
            inputMode="numeric"
            value={text}
            aria-invalid={!ok}
            onChange={(e) => {
              setText(e.target.value);
              const v = Number(e.target.value);
              if (/^\d+$/.test(e.target.value) && v >= 72 && v <= 1200) onChange(v);
            }}
            onBlur={() => setText(String(dpi))}
            className={`${input} w-20 tabular-nums`}
          />
          <span className="text-dim text-sm">DPI</span>
        </span>
      </Field>
      {!ok && <p className="pb-1.5 pl-[8.75rem] text-ember text-xs">Type 72 to 1,200.</p>}
    </>
  );
}

function SpreadsSection({
  chosen,
  spreadIds,
  designSelection,
}: {
  chosen: readonly number[];
  spreadIds: readonly number[];
  designSelection: readonly number[];
}) {
  const change = useExport((s) => s.change);
  const numbers = spreadNumbers(chosen, spreadIds);
  const some = chosen.length > 0 && numbers.length > 0;
  const [text, setText] = useState(some ? rangeText(numbers) : "");
  const [error, setError] = useState<string | null>(null);
  const selected = designSelection.filter((id) => spreadIds.includes(id));

  const use = (ids: readonly number[]) => {
    setText(rangeText(spreadNumbers(ids, spreadIds)));
    setError(null);
    change({ spreads: [...ids] });
  };
  const pick = (mode: "all" | "some") => {
    if (mode === "all") {
      setError(null);
      change({ spreads: [] });
    } else {
      use(selected.length > 0 ? selected : spreadIds.slice(0, 1));
    }
  };
  return (
    <Section title="Spreads">
      <Choice
        label="Export"
        value={some ? "some" : "all"}
        options={[
          { value: "all", label: `All ${spreadIds.length}` },
          { value: "some", label: "Some" },
        ]}
        onChange={pick}
        disabled={spreadIds.length < 2}
      />
      {some && (
        <>
          <Field label="Numbers">
            <input
              aria-label="Spread numbers"
              value={text}
              aria-invalid={error !== null}
              placeholder="1-10, 12"
              onChange={(e) => {
                setText(e.target.value);
                const parsed = parseRange(e.target.value, spreadIds);
                if ("error" in parsed) setError(parsed.error);
                else {
                  setError(null);
                  change({ spreads: parsed.ids });
                }
              }}
              className={input}
            />
          </Field>
          {error ? (
            <p className="pb-1.5 pl-[8.75rem] text-ember text-xs">{error}</p>
          ) : (
            selected.length > 0 && (
              <p className="pb-1.5 pl-[8.75rem]">
                <button type="button" onClick={() => use(selected)} className="text-gold text-xs">
                  Use the {selected.length} selected on the Design page
                </button>
              </p>
            )
          )}
        </>
      )}
    </Section>
  );
}

function FolderSection() {
  const folder = useExport((s) => s.folder);
  const defaultFolder = useExport((s) => s.defaultFolder);
  const chooseFolder = useExport((s) => s.chooseFolder);
  const useDefaultFolder = useExport((s) => s.useDefaultFolder);
  const shown = folder ?? defaultFolder ?? "";
  return (
    <Section title="Folder">
      <p className="break-all text-mist text-sm" title={shown}>
        {shown}
      </p>
      <p className="mt-1.5 flex gap-4">
        <button type="button" onClick={() => void chooseFolder()} className={link}>
          Change…
        </button>
        {folder !== null && (
          <button type="button" onClick={useDefaultFolder} className={link}>
            Use the usual folder
          </button>
        )}
      </p>
      <p className="mt-1.5 text-dim text-xs">
        PixAlbum writes only here, never into your photo folders. Exporting again replaces just the
        spreads that changed.
      </p>
    </Section>
  );
}
