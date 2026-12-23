import { useEffect, useState } from "react";

const SHOWN_MS = 2400;

/** A short message over the page that fades after a moment. `messageKey` changes per message. */
export function Toast({
  message,
  messageKey,
  raised = false,
}: {
  message: string | null;
  messageKey: number;
  /** Lifted above a bottom strip. */
  raised?: boolean;
}) {
  const [visible, setVisible] = useState(false);

  useEffect(() => {
    if (messageKey === 0) return;
    setVisible(true);
    const timer = setTimeout(() => setVisible(false), SHOWN_MS);
    return () => clearTimeout(timer);
  }, [messageKey]);

  return (
    <output
      aria-live="polite"
      className={`pointer-events-none absolute left-1/2 z-10 -translate-x-1/2 rounded-lg border border-line bg-raised/95 px-3.5 py-2 text-ink text-sm shadow-[0_8px_24px_rgba(0,0,0,0.45)] transition-opacity duration-200 motion-reduce:transition-none ${
        raised ? "bottom-28" : "bottom-6"
      } ${visible && message ? "opacity-100" : "opacity-0"}`}
    >
      {message}
    </output>
  );
}
