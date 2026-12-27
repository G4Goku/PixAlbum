import type { AlbumView_Serialize as AlbumView, CoverSpec } from "@pixalbum/bindings";
import { type KeyboardEvent, useEffect, useState } from "react";
import { mm } from "../../../lib/album";
import { mmText, PAPERS, spineText } from "../../../lib/cover";
import { removeCover, setCoverSpec } from "../../../store/cover";
import { CHIP } from "./MaskSection";
import { PanelSection } from "./PanelSection";

const FIELD =
  "mt-1 w-full rounded-lg border border-line bg-canvas/60 px-2 py-1 text-ink text-sm tabular-nums placeholder:text-dim";

const LAB: { key: "wrapMm" | "jointMm" | "overhangMm" | "boardsMm"; name: string; tip: string }[] =
  [
    { key: "wrapMm", name: "Wrap", tip: "Printed past the boards, to fold round them" },
    { key: "jointMm", name: "Joint", tip: "The hinge between the spine and each board" },
    { key: "overhangMm", name: "Overhang", tip: "How far the boards stand out past the pages" },
    { key: "boardsMm", name: "Boards", tip: "Added to the spine for the two boards" },
  ];

/**
 * With nothing selected on the cover: the paper the spine is worked out from, the lab's own
 * spine width if it gave one, the lab's other sizes, and removing the cover.
 */
export function CoverSection({ view }: { view: AlbumView }) {
  const cover = view.album.cover;
  const parts = view.cover?.parts;
  if (!cover || !parts) return null;
  const spec = cover.spec;
  const spine = mm(parts.spine);
  const typed = spec.spineMm !== null && spec.spineMm !== undefined;
  const set = (change: Partial<CoverSpec>) => void setCoverSpec({ ...spec, ...change });

  return (
    <PanelSection title="Cover">
      <p className="text-mist text-xs">{spineText(spec, spine, view.album.spreads.length)}</p>
      <fieldset className="mt-3">
        <legend className="text-mist text-xs">Paper</legend>
        <div className="mt-1 grid gap-0.5">
          {PAPERS.map((p) => (
            <button
              key={p.id}
              type="button"
              aria-pressed={spec.paper === p.id}
              onClick={() => set({ paper: p.id })}
              title={`${p.mm} mm a sheet`}
              className={CHIP}
            >
              {p.name}
            </button>
          ))}
        </div>
      </fieldset>
      <div className="mt-3">
        <MmField
          label="Spine from the lab"
          value={typed ? mm(spec.spineMm ?? null) : null}
          placeholder={mmText(mm(view.cover?.estimateMm ?? null))}
          min={3}
          max={120}
          onCommit={(v) => set({ spineMm: v })}
        />
        {typed && (
          <button
            type="button"
            onClick={() => set({ spineMm: null })}
            className="mt-1 rounded-lg px-2 py-1 text-mist text-xs hover:bg-raised hover:text-ink"
          >
            Use the estimate
          </button>
        )}
      </div>
      <details className="mt-3">
        <summary className="cursor-pointer text-mist text-xs hover:text-ink">Lab sizes</summary>
        <div className="mt-1 grid grid-cols-2 gap-2">
          {LAB.map((f) => (
            <MmField
              key={f.key}
              label={f.name}
              title={f.tip}
              value={mm(spec[f.key])}
              min={f.key === "wrapMm" ? 5 : 0}
              max={f.key === "wrapMm" ? 25 : f.key === "jointMm" ? 20 : 10}
              onCommit={(v) => {
                if (v !== null) set({ [f.key]: v } as Partial<CoverSpec>);
              }}
            />
          ))}
        </div>
      </details>
      <button
        type="button"
        onClick={() => void removeCover()}
        className="mt-3 rounded-lg px-2 py-1 text-mist text-xs hover:bg-raised hover:text-ink"
      >
        Remove the cover
      </button>
    </PanelSection>
  );
}

/** A length in mm, changed when Enter is pressed or the field is left; empty gives null. */
function MmField({
  label,
  title,
  value,
  placeholder,
  min,
  max,
  onCommit,
}: {
  label: string;
  title?: string;
  value: number | null;
  placeholder?: string;
  min: number;
  max: number;
  onCommit: (v: number | null) => void;
}) {
  const shown = value === null ? "" : mmText(value);
  const [text, setText] = useState(shown);
  useEffect(() => setText(shown), [shown]);
  const commit = () => {
    const t = text.trim();
    if (t === "") {
      if (value !== null) onCommit(null);
      return;
    }
    const v = Number(t);
    if (!Number.isFinite(v) || v < min || v > max) {
      setText(shown);
      return;
    }
    if (v !== value) onCommit(v);
  };
  const onKey = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") commit();
    if (e.key === "Escape") setText(shown);
  };
  return (
    <label className="block min-w-0 text-dim text-xs" title={title ?? `${min} to ${max} mm`}>
      {label}
      <input
        inputMode="decimal"
        value={text}
        placeholder={placeholder}
        onChange={(e) => setText(e.target.value)}
        onBlur={commit}
        onKeyDown={onKey}
        aria-label={`${label} in mm`}
        className={FIELD}
      />
    </label>
  );
}
