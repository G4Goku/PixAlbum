import { shortcutKeys } from "../lib/shortcuts";

/** Renders a shortcut such as "Mod+K" as keycaps. */
export function Kbd({ shortcut }: { shortcut: string }) {
  return (
    <span className="flex items-center gap-1">
      {shortcutKeys(shortcut).map((key) => (
        <kbd
          key={key}
          className="min-w-5 rounded border border-line bg-canvas/60 px-1.5 py-px text-center font-sans text-[0.6875rem] text-dim"
        >
          {key}
        </kbd>
      ))}
    </span>
  );
}
