import type { ReactNode } from "react";

/** A titled part of a side panel, with an optional note on the right of the title. */
export function PanelSection({
  title,
  hint,
  children,
}: {
  title: string;
  hint?: string;
  children: ReactNode;
}) {
  return (
    <section>
      <h2 className="mb-1.5 flex justify-between font-medium text-dim text-xs">
        {title}
        {hint && <span className="font-normal">{hint}</span>}
      </h2>
      {children}
    </section>
  );
}
