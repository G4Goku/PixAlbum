import type { Preset_Serialize as Preset } from "@pixalbum/bindings";
import { useState } from "react";
import {
  BINDING_NAMES,
  GROUP_NAMES,
  groupPresets,
  spreadAspect,
  spreadSize,
} from "../../lib/album";
import { type Draft, MAX_START_SPREADS } from "../../lib/albumWizard";
import { useAlbum } from "../../store/album";
import { CustomSizeForm } from "./CustomSizeForm";
import { SpreadShape } from "./SpreadShape";

/** Step 2: the print size (built-in or the user's own) and how many spreads to start with. */
export function WizardSize({
  draft,
  onChange,
}: {
  draft: Draft;
  onChange: (patch: Partial<Draft>) => void;
}) {
  const presets = useAlbum((s) => s.presets);
  const [custom, setCustom] = useState(false);

  return (
    <div className="flex flex-col gap-5">
      <label className="flex items-center gap-3 text-sm">
        <span className="font-medium">Spreads to start with</span>
        <input
          type="number"
          min={1}
          max={MAX_START_SPREADS}
          value={Number.isNaN(draft.spreads) ? "" : draft.spreads}
          onChange={(e) => onChange({ spreads: e.target.valueAsNumber })}
          className="w-20 rounded-lg border border-line bg-canvas/60 px-3 py-1.5 text-ink tabular-nums"
        />
        <span className="text-dim text-xs">Add or remove spreads at any time.</span>
      </label>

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
                  selected={draft.preset?.id === p.id}
                  onPick={() => onChange({ preset: p })}
                />
              ))}
            </div>
          </fieldset>
        ))}

      {custom ? (
        <CustomSizeForm
          onSaved={(preset) => {
            onChange({ preset });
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
  onPick,
}: {
  preset: Preset;
  selected: boolean;
  onPick: () => void;
}) {
  const aspect = spreadAspect(preset);
  return (
    <button
      type="button"
      aria-pressed={selected}
      onClick={onPick}
      className={`flex flex-col gap-2.5 rounded-lg border px-3 pt-3 pb-2.5 text-left ${
        selected ? "border-gold bg-gold/10" : "border-line/70 hover:border-mist/40"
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
