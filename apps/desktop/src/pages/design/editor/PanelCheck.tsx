/** A labelled checkbox in the side panel; a change saves at once. */
export function PanelCheck({
  label,
  checked,
  disabled,
  onChange,
}: {
  label: string;
  checked: boolean;
  disabled?: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <label className="mt-2 flex cursor-pointer items-center gap-2 text-mist text-sm has-disabled:cursor-not-allowed has-disabled:opacity-40">
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
        className="size-4 accent-gold"
      />
      {label}
    </label>
  );
}
