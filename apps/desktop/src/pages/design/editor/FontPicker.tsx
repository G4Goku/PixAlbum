import { FONTS, type FontGroup } from "@pixalbum/renderer";
import { ChevronDown } from "lucide-react";
import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { cssFamily, loadCssFonts, sampleFile } from "../../../lib/editor/fonts";

const GROUPS: { group: FontGroup; name: string }[] = [
  { group: "serif", name: "Serif" },
  { group: "sans", name: "Sans serif" },
  { group: "script", name: "Script" },
  { group: "indic", name: "Indian scripts" },
];

const files = (families: readonly string[]) =>
  families.map(sampleFile).filter((f): f is string => f !== undefined);

/**
 * The bundled families, grouped, each shown in its own face (an Indian script family by a word
 * in its script). Arrow keys move, Enter picks, Esc closes.
 */
export function FontPicker({
  value,
  disabled,
  onChange,
}: {
  value: string;
  disabled?: boolean;
  onChange: (family: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLDivElement>(null);

  useEffect(() => void loadCssFonts(files([value])), [value]);
  useEffect(() => {
    if (!open) return;
    void loadCssFonts(files(FONTS.families.map((f) => f.family)));
    list.current?.querySelector<HTMLElement>('[aria-selected="true"]')?.focus();
    const away = (e: PointerEvent) => {
      const t = e.target as Node;
      if (!list.current?.contains(t) && !button.current?.contains(t)) setOpen(false);
    };
    window.addEventListener("pointerdown", away, true);
    return () => window.removeEventListener("pointerdown", away, true);
  }, [open]);

  const close = () => {
    setOpen(false);
    button.current?.focus();
  };
  const pick = (family: string) => {
    close();
    if (family !== value) onChange(family);
  };
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    const options = [...(list.current?.querySelectorAll<HTMLElement>('[role="option"]') ?? [])];
    const at = options.indexOf(document.activeElement as HTMLElement);
    const go = (i: number) => options[Math.max(0, Math.min(options.length - 1, i))]?.focus();
    if (e.key === "ArrowDown") go(at + 1);
    else if (e.key === "ArrowUp") go(at - 1);
    else if (e.key === "Home") go(0);
    else if (e.key === "End") go(options.length - 1);
    else if (e.key === "Escape" || e.key === "Tab") close();
    else return;
    // Page shortcuts (nudging, closing the editor) wait while the list is open.
    e.preventDefault();
    e.stopPropagation();
  };

  return (
    <div className="relative">
      <button
        ref={button}
        type="button"
        disabled={disabled}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-label={`Font: ${value}`}
        onClick={() => setOpen((o) => !o)}
        className="flex w-full items-center justify-between gap-2 rounded-lg border border-line bg-panel px-2.5 py-1.5 text-left text-ink disabled:opacity-40"
      >
        <span className="truncate" style={{ fontFamily: cssFamily(value) }}>
          {value}
        </span>
        <ChevronDown className="size-3.5 shrink-0 text-dim" aria-hidden="true" />
      </button>
      {open && (
        <div
          ref={list}
          role="listbox"
          aria-label="Fonts"
          tabIndex={-1}
          onKeyDown={onKeyDown}
          className="absolute right-0 left-0 z-20 mt-1 max-h-96 overflow-y-auto rounded-lg border border-line bg-canvas p-1 shadow-xl"
        >
          {GROUPS.map(({ group, name }) => (
            // biome-ignore lint/a11y/useSemanticElements: a group of options inside the list box, not a form.
            <div key={group} role="group" aria-label={name}>
              <div className="px-2 pt-2 pb-1 text-dim text-xs">{name}</div>
              {FONTS.families
                .filter((f) => f.group === group)
                .map((f) => (
                  <button
                    key={f.family}
                    type="button"
                    role="option"
                    aria-selected={f.family === value}
                    aria-label={f.family}
                    onClick={() => pick(f.family)}
                    className="block w-full rounded-md px-2 py-1 text-left text-ink hover:bg-raised focus:bg-raised focus:outline-none aria-selected:text-gold"
                  >
                    <span
                      // Script faces draw small for their size, so they get a larger one.
                      className={`block truncate ${group === "script" ? "text-xl" : "text-base"}`}
                      style={{ fontFamily: cssFamily(f.family) }}
                    >
                      {f.sample}
                    </span>
                    {group === "indic" && (
                      <span className="block text-dim text-xs">
                        {f.family.replace("Noto Sans ", "")}
                      </span>
                    )}
                  </button>
                ))}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
