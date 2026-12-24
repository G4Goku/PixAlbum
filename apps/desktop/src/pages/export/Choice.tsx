import type { ReactNode } from "react";

/** A labelled row of buttons, one pressed: a short choice such as the file type. */
export function Choice<T extends string | number>({
  label,
  value,
  options,
  onChange,
  disabled,
}: {
  label: string;
  value: T;
  options: readonly { value: T; label: string; title?: string }[];
  onChange: (value: T) => void;
  disabled?: boolean;
}) {
  return (
    <Field label={label}>
      <fieldset aria-label={label} className="flex min-w-0 rounded-lg border border-line p-0.5">
        {options.map((o) => (
          <button
            key={o.value}
            type="button"
            aria-pressed={o.value === value}
            title={o.title}
            disabled={disabled}
            onClick={() => onChange(o.value)}
            className="flex-auto whitespace-nowrap rounded-md px-2 py-1 text-mist text-sm hover:text-ink disabled:cursor-not-allowed disabled:opacity-40 aria-pressed:bg-raised aria-pressed:text-ink"
          >
            {o.label}
          </button>
        ))}
      </fieldset>
    </Field>
  );
}

/** A setting's name on the left, its control on the right. */
export function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="grid grid-cols-[7rem_1fr] items-center gap-3 py-1.5">
      <span className="text-dim text-sm">{label}</span>
      {children}
    </div>
  );
}

/** A group of settings with a heading. */
export function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="border-line/60 border-t pt-4 pb-3 first:border-t-0 first:pt-0">
      <h2 className="mb-1.5 font-medium text-sm">{title}</h2>
      {children}
    </section>
  );
}
