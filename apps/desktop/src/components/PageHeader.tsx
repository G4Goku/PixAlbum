import { Search } from "lucide-react";
import type { ReactNode } from "react";
import { useUi } from "../store/ui";
import { Kbd } from "./Kbd";

/** The top row of every page: its title, optional context beside it, page actions and the palette button. */
export function PageHeader({
  title,
  context,
  actions,
}: {
  /** The page name, or something richer such as an editable album name. */
  title: ReactNode;
  context?: ReactNode;
  /** Buttons for this page, left of the palette button. */
  actions?: ReactNode;
}) {
  const setPaletteOpen = useUi((s) => s.setPaletteOpen);

  return (
    <header className="flex items-center justify-between gap-6 px-8 pt-6 pb-5">
      <div className="flex min-w-0 items-baseline gap-4">
        <h1 id="page-title" className="min-w-0 font-semibold text-[1.75rem] tracking-[-0.015em]">
          {title}
        </h1>
        {context}
      </div>
      <div className="flex shrink-0 items-center gap-3">
        {actions}
        <button
          type="button"
          onClick={() => setPaletteOpen(true)}
          className="flex shrink-0 items-center gap-3 rounded-lg border border-line bg-panel px-3 py-1.5 text-dim text-sm hover:text-mist"
        >
          <Search className="size-4" aria-hidden="true" />
          Search
          <Kbd shortcut="Mod+K" />
        </button>
      </div>
    </header>
  );
}
