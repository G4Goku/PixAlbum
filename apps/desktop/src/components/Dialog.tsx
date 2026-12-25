import { X } from "lucide-react";
import { type ReactNode, useEffect, useId, useRef } from "react";

/**
 * A modal dialog with a title bar and a close button; Esc closes it too. An element inside with
 * `data-autofocus` gets the focus when it opens (React's `autoFocus` runs before the dialog
 * opens, and opening moves the focus to the close button).
 */
export function Dialog({
  open,
  onClose,
  title,
  width = "w-[min(36rem,92vw)]",
  children,
}: {
  open: boolean;
  onClose: () => void;
  title: string;
  /** A Tailwind width class. */
  width?: string;
  children: ReactNode;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const titleId = useId();

  useEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    if (open && !dialog.open) {
      dialog.showModal();
      dialog.querySelector<HTMLElement>("[data-autofocus]")?.focus();
    }
    if (!open && dialog.open) dialog.close();
  }, [open]);

  return (
    <dialog
      ref={ref}
      onClose={onClose}
      aria-labelledby={titleId}
      // Pinned near the top, not centred: as the content grows, the controls stay put. A click
      // on plain text focuses the dialog itself; it draws no ring (its controls keep theirs).
      className={`mx-auto mt-[10vh] focus-visible:outline-none ${width} rounded-xl border border-line bg-raised p-0 text-ink shadow-[0_24px_64px_rgba(0,0,0,0.55)] backdrop:bg-black/55`}
    >
      <header className="flex items-center justify-between border-line border-b px-5 py-4">
        <h2 id={titleId} className="font-semibold text-base">
          {title}
        </h2>
        <button
          type="button"
          onClick={onClose}
          aria-label="Close"
          className="rounded-md p-1 text-dim hover:bg-line/60 hover:text-ink"
        >
          <X className="size-4" aria-hidden="true" />
        </button>
      </header>
      {open && children}
    </dialog>
  );
}
