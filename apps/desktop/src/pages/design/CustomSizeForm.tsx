import type { Binding, Preset_Serialize as Preset, Unit } from "@pixalbum/bindings";
import { type KeyboardEvent, useState } from "react";
import { BINDING_NAMES, type CustomSize, checkCustomSize, customPreset } from "../../lib/album";
import { useAlbum } from "../../store/album";

const field =
  "mt-1 w-full rounded-lg border border-line bg-canvas/60 px-3 py-1.5 text-ink text-sm placeholder:text-dim/70";

/** A page size of the user's own, saved for later albums too. */
export function CustomSizeForm({
  onSaved,
  onCancel,
}: {
  onSaved: (preset: Preset) => void;
  onCancel: () => void;
}) {
  const savePreset = useAlbum((s) => s.savePreset);
  const [size, setSize] = useState<CustomSize>({
    name: "",
    w: 12,
    h: 12,
    unit: "in",
    binding: "layflat",
    pagesPerSpread: 2,
  });
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const set = (patch: Partial<CustomSize>) => setSize((s) => ({ ...s, ...patch }));

  const save = async () => {
    const problem = checkCustomSize(size);
    if (problem) {
      setError(problem);
      return;
    }
    setBusy(true);
    const result = await savePreset(customPreset(size));
    setBusy(false);
    if (typeof result === "string") setError(result);
    else onSaved(result);
  };
  // Enter saves the size instead of moving the wizard on.
  const onKey = (e: KeyboardEvent) => {
    if (e.key === "Enter") {
      e.preventDefault();
      void save();
    }
  };

  return (
    <div className="rounded-lg border border-line bg-canvas/40 p-4">
      <h4 className="font-medium text-sm">Custom size</h4>
      <div className="mt-3 grid grid-cols-[2fr_1fr_1fr_1fr] gap-3">
        <label className="text-dim text-xs">
          Name
          <input
            // biome-ignore lint/a11y/noAutofocus: the form appears because the user asked for it.
            autoFocus
            value={size.name}
            onChange={(e) => set({ name: e.target.value })}
            onKeyDown={onKey}
            maxLength={60}
            placeholder="My lab's 11 × 17"
            className={field}
          />
        </label>
        <label className="text-dim text-xs">
          Page width
          <input
            type="number"
            step="any"
            value={Number.isNaN(size.w) ? "" : size.w}
            onChange={(e) => set({ w: e.target.valueAsNumber })}
            onKeyDown={onKey}
            className={`${field} tabular-nums`}
          />
        </label>
        <label className="text-dim text-xs">
          Page height
          <input
            type="number"
            step="any"
            value={Number.isNaN(size.h) ? "" : size.h}
            onChange={(e) => set({ h: e.target.valueAsNumber })}
            onKeyDown={onKey}
            className={`${field} tabular-nums`}
          />
        </label>
        <label className="text-dim text-xs">
          Unit
          <select
            value={size.unit}
            onChange={(e) => set({ unit: e.target.value as Unit })}
            className={field}
          >
            <option value="in">inches</option>
            <option value="cm">cm</option>
            <option value="mm">mm</option>
          </select>
        </label>
        <label className="col-span-2 text-dim text-xs">
          Binding
          <select
            value={size.binding}
            onChange={(e) => set({ binding: e.target.value as Binding })}
            className={field}
          >
            {(Object.keys(BINDING_NAMES) as Binding[]).map((b) => (
              <option key={b} value={b}>
                {BINDING_NAMES[b]}
              </option>
            ))}
          </select>
        </label>
        <label className="col-span-2 text-dim text-xs">
          Each spread is
          <select
            value={size.pagesPerSpread}
            onChange={(e) => set({ pagesPerSpread: e.target.value === "1" ? 1 : 2 })}
            className={field}
          >
            <option value="2">two pages side by side</option>
            <option value="1">one page or sheet</option>
          </select>
        </label>
      </div>
      {error && (
        <p role="alert" className="mt-3 text-ember text-sm">
          {error}
        </p>
      )}
      <div className="mt-4 flex justify-end gap-2">
        <button
          type="button"
          onClick={onCancel}
          className="rounded-lg px-3.5 py-1.5 text-mist text-sm hover:bg-line/50 hover:text-ink"
        >
          Cancel
        </button>
        <button
          type="button"
          disabled={busy}
          onClick={() => void save()}
          className="rounded-lg border border-line px-3.5 py-1.5 text-ink text-sm hover:bg-line/50 disabled:opacity-45"
        >
          Save size
        </button>
      </div>
    </div>
  );
}
