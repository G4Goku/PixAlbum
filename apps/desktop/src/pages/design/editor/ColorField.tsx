import { useEffect, useRef } from "react";

/**
 * A colour in the side panel: the system picker, shown live while it is open and saved when it
 * closes, and swatches taken from the spread's photos, saved on click.
 */
export function ColorField({
  label,
  value,
  swatches,
  disabled,
  onPreview,
  onChange,
}: {
  label: string;
  value: string;
  swatches: readonly string[];
  disabled?: boolean;
  onPreview: (color: string) => void;
  onChange: (color: string) => void;
}) {
  const ref = useRef<HTMLInputElement>(null);
  const changed = useRef(onChange);
  changed.current = onChange;
  // React's onChange is the input event; the native change event comes once the picker closes.
  useEffect(() => {
    const input = ref.current;
    if (!input) return;
    const done = () => changed.current(input.value.toUpperCase());
    input.addEventListener("change", done);
    return () => input.removeEventListener("change", done);
  }, []);
  return (
    <div className="mt-2 flex items-center gap-2">
      <span className="w-16 shrink-0 text-mist text-sm">{label}</span>
      <input
        ref={ref}
        type="color"
        aria-label={label}
        disabled={disabled}
        value={value.toLowerCase()}
        onChange={(e) => onPreview(e.target.value.toUpperCase())}
        className="h-6 w-8 shrink-0 cursor-pointer rounded border border-line bg-transparent p-0 disabled:cursor-not-allowed disabled:opacity-40"
      />
      <div className="flex flex-wrap gap-1">
        {swatches.map((c) => (
          <button
            key={c}
            type="button"
            disabled={disabled}
            title={`${c}, from this spread's photos`}
            aria-label={`${label} ${c}`}
            onClick={() => onChange(c)}
            style={{ background: c }}
            className="size-4 rounded-sm border border-line hover:outline hover:outline-gold disabled:opacity-40 disabled:hover:outline-none"
          />
        ))}
      </div>
    </div>
  );
}
