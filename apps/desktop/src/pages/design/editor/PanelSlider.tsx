import { useState } from "react";

/**
 * A labelled slider in the side panel: shows its value live while it moves and saves once when
 * let go (pointer up, key up, or leaving it).
 */
export function PanelSlider({
  label,
  value,
  min,
  max,
  step,
  format,
  disabled,
  onPreview,
  onCommit,
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  format: (value: number) => string;
  disabled?: boolean;
  onPreview: (value: number) => void;
  onCommit: (value: number) => void;
}) {
  const [moving, setMoving] = useState<number | null>(null);
  const shown = moving ?? value;
  const end = () => {
    if (moving === null) return;
    setMoving(null);
    onCommit(moving);
  };
  return (
    <label className="mt-2 block">
      <span className="flex justify-between text-sm">
        <span className="text-mist">{label}</span>
        <span className="text-ink tabular-nums">{format(shown)}</span>
      </span>
      <input
        type="range"
        min={min}
        max={Math.max(max, value)}
        step={step}
        value={shown}
        disabled={disabled}
        onChange={(e) => {
          const v = Number(e.target.value);
          setMoving(v);
          onPreview(v);
        }}
        onPointerUp={end}
        onKeyUp={end}
        onBlur={end}
        className="mt-1 w-full accent-gold disabled:opacity-40"
      />
    </label>
  );
}
