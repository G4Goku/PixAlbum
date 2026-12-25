import type { Preset_Serialize as Preset } from "@pixalbum/bindings";
import { useState } from "react";
import {
  BINDING_NAMES,
  GROUP_NAMES,
  groupPresets,
  sameSize,
  spreadAspect,
  spreadSize,
} from "../../lib/album";
import type { Draft } from "../../lib/albumWizard";
import { useAlbum } from "../../store/album";
import { CustomSizeForm } from "./CustomSizeForm";
import { SpreadShape } from "./SpreadShape";

/** Step 2: the print size, built-in or the user's own. */
export function WizardSize({
  draft,
  onChange,
}: {
  draft: Draft;
  onChange: (patch: Partial<Draft>) => void;
}) {
  return (
    <SizePicker selected={draft.preset?.id ?? null} onPick={(preset) => onChange({ preset })} />
  );
}

/** The print sizes, built-in or the user's own, with "Custom size…". Sizes the same as
 * `current` (an album's own) cannot be picked. */
export function SizePicker({
  selected,
  onPick,
  current,
}: {
  selected: string | null;
  onPick: (preset: Preset) => void;
  current?: Preset;
}) {
  const presets = useAlbum((s) => s.presets);
  const [custom, setCustom] = useState(false);

  return (
    <div className="flex flex-col gap-5">
      {!presets && <p className="text-dim text-sm">Loading sizes…</p>}
      {presets &&
        groupPresets(presets).map(([group, list]) => (
          <fieldset key={group}>
            <legend className="mb-2 text-dim text-xs">{GROUP_NAMES[group]}</legend>
            <div className="grid grid-cols-[repeat(auto-fill,minmax(10.75rem,1fr))] gap-2">
              {list.map((p) => (
                <PresetCard
                  key={p.id}
                  preset={p}
                  selected={selected === p.id}
                  own={current !== undefined && sameSize(p, current)}
                  onPick={() => onPick(p)}
                />
              ))}
            </div>
          </fieldset>
        ))}

      {custom ? (
        <CustomSizeForm
          onSaved={(preset) => {
            onPick(preset);
            setCustom(false);
          }}
          onCancel={() => setCustom(false)}
        />
      ) : (
        <button
          type="button"
          onClick={() => setCustom(true)}
          className="self-start rounded-lg border border-line px-3.5 py-2 text-mist text-sm hover:bg-line/50 hover:text-ink"
        >
          Custom size…
        </button>
      )}
    </div>
  );
}

function PresetCard({
  preset,
  selected,
  own = false,
  onPick,
}: {
  preset: Preset;
  selected: boolean;
  /** The album's own size: shown, but not offered. */
  own?: boolean;
  onPick: () => void;
}) {
  const aspect = spreadAspect(preset);
  return (
    <button
      type="button"
      aria-pressed={selected}
      disabled={own}
      title={own ? "The album's own size" : undefined}
      onClick={onPick}
      className={`flex flex-col gap-2.5 rounded-lg border px-3 pt-3 pb-2.5 text-left disabled:cursor-not-allowed disabled:opacity-40 ${
        selected ? "border-gold bg-gold/10" : "border-line/70 enabled:hover:border-mist/40"
      }`}
    >
      <span className="flex h-7 items-center">
        <SpreadShape
          aspect={aspect}
          pages={preset.pagesPerSpread}
          height={aspect > 2.6 ? 16 : 22}
          muted
        />
      </span>
      <span className="text-ink text-sm leading-tight">{preset.name}</span>
      <span className="text-dim text-xs leading-snug">
        {BINDING_NAMES[preset.binding]}
        <br />
        {spreadSize(preset)} open
      </span>
    </button>
  );
}
