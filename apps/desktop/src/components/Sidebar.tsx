import { CircleHelp, Search, Settings } from "lucide-react";
import { PAGES } from "../lib/pages";
import { useUi } from "../store/ui";
import { Kbd } from "./Kbd";
import { FlapMark, LogoMark } from "./Logo";

/** The workflow rail: Library → Cull → Design → Export as one connected path. */
export function Sidebar() {
  const page = useUi((s) => s.page);
  const goTo = useUi((s) => s.goTo);
  const setPaletteOpen = useUi((s) => s.setPaletteOpen);
  const setSettingsOpen = useUi((s) => s.setSettingsOpen);
  const setHelpOpen = useUi((s) => s.setHelpOpen);

  return (
    <nav
      aria-label="Album workflow"
      className="flex min-h-0 flex-col border-line/70 border-r bg-panel"
    >
      <div className="flex items-center gap-2.5 px-5 pt-5 pb-7">
        <LogoMark className="h-6 w-auto" />
        <span className="text-[1.0625rem] text-ink tracking-[-0.01em]">
          <span className="font-semibold">Pix</span>Album
        </span>
      </div>

      <ol className="relative px-3 before:absolute before:top-5 before:bottom-5 before:left-[1.84rem] before:w-px before:bg-line">
        {PAGES.map((p) => {
          const active = p.id === page;
          return (
            <li key={p.id}>
              <button
                type="button"
                onClick={() => goTo(p.id)}
                aria-current={active ? "step" : undefined}
                className={`group flex w-full items-start gap-3.5 rounded-lg px-3 py-2.5 text-left transition-colors ${
                  active ? "bg-raised" : "hover:bg-raised/50"
                }`}
              >
                <span className="relative z-10 mt-[0.3rem] flex h-3 w-4 shrink-0 items-center justify-center">
                  {active ? (
                    <FlapMark className="h-3 w-4" />
                  ) : (
                    <span className="size-[0.4375rem] rounded-full border border-dim/70 bg-panel group-hover:border-mist" />
                  )}
                </span>
                <span className="flex flex-col">
                  <span className={`font-medium text-sm ${active ? "text-ink" : "text-mist"}`}>
                    {p.label}
                  </span>
                  <span className="text-dim text-xs">{p.hint}</span>
                </span>
              </button>
            </li>
          );
        })}
      </ol>

      <div className="mt-auto flex flex-col gap-1 border-line/70 border-t p-3">
        <button
          type="button"
          onClick={() => setPaletteOpen(true)}
          className="flex items-center gap-3 rounded-lg px-3 py-2 text-mist text-sm hover:bg-raised/50"
        >
          <Search className="size-4 text-dim" aria-hidden="true" />
          <span className="flex-1 text-left">Search</span>
          <Kbd shortcut="Mod+K" />
        </button>
        <button
          type="button"
          onClick={() => setHelpOpen(true)}
          className="flex items-center gap-3 rounded-lg px-3 py-2 text-mist text-sm hover:bg-raised/50"
        >
          <CircleHelp className="size-4 text-dim" aria-hidden="true" />
          <span className="flex-1 text-left">Help</span>
          <Kbd shortcut="F1" />
        </button>
        <button
          type="button"
          onClick={() => setSettingsOpen(true)}
          className="flex items-center gap-3 rounded-lg px-3 py-2 text-mist text-sm hover:bg-raised/50"
        >
          <Settings className="size-4 text-dim" aria-hidden="true" />
          <span className="flex-1 text-left">Settings</span>
        </button>
      </div>
    </nav>
  );
}
