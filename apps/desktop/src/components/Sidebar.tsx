import { CircleHelp, PanelLeftClose, PanelLeftOpen, Search, Settings } from "lucide-react";
import type { ComponentType } from "react";
import { PAGES } from "../lib/pages";
import { shortcutKeys } from "../lib/shortcuts";
import { usePanels } from "../store/panels";
import { useUi } from "../store/ui";
import { Kbd } from "./Kbd";
import { FlapMark, LogoMark } from "./Logo";

/**
 * The workflow rail: Library → Cull → Design → Export as one connected path. Small, it is a
 * narrow column of icons with the names as tooltips.
 */
export function Sidebar() {
  const small = usePanels((s) => s.smallMenu);
  const toggleMenu = usePanels((s) => s.toggleMenu);
  const setPaletteOpen = useUi((s) => s.setPaletteOpen);
  const setSettingsOpen = useUi((s) => s.setSettingsOpen);
  const setHelpOpen = useUi((s) => s.setHelpOpen);

  return (
    <nav
      aria-label="Album workflow"
      className="flex min-h-0 flex-col overflow-y-auto border-line/70 border-r bg-panel"
    >
      <div className={`flex items-center gap-2.5 pt-5 pb-7 ${small ? "justify-center" : "px-5"}`}>
        <LogoMark className="h-6 w-auto" />
        {!small && (
          <span className="text-[1.0625rem] text-ink tracking-[-0.01em]">
            <span className="font-semibold">Pix</span>Album
          </span>
        )}
      </div>

      {small ? <SmallPages /> : <Pages />}

      <div
        className={`mt-auto flex flex-col gap-1 border-line/70 border-t ${small ? "p-2" : "p-3"}`}
      >
        <Item
          small={small}
          name="Search"
          shortcut="Mod+K"
          Icon={Search}
          onClick={() => setPaletteOpen(true)}
        />
        <Item
          small={small}
          name="Help"
          shortcut="F1"
          Icon={CircleHelp}
          onClick={() => setHelpOpen(true)}
        />
        <Item small={small} name="Settings" Icon={Settings} onClick={() => setSettingsOpen(true)} />
        <Item
          small={small}
          name={small ? "Show the full menu" : "Small menu"}
          Icon={small ? PanelLeftOpen : PanelLeftClose}
          onClick={toggleMenu}
        />
      </div>
    </nav>
  );
}

function Pages() {
  const page = useUi((s) => s.page);
  const goTo = useUi((s) => s.goTo);
  return (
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
  );
}

function SmallPages() {
  const page = useUi((s) => s.page);
  const goTo = useUi((s) => s.goTo);
  return (
    <ol className="flex flex-col gap-1 px-2">
      {PAGES.map((p) => {
        const active = p.id === page;
        return (
          <li key={p.id}>
            <button
              type="button"
              onClick={() => goTo(p.id)}
              aria-current={active ? "step" : undefined}
              aria-label={p.label}
              title={`${p.label} (${shortcutKeys(p.shortcut).join("+")})`}
              className={`flex w-full justify-center rounded-lg py-2.5 ${
                active ? "bg-raised text-gold" : "text-mist hover:bg-raised/50 hover:text-ink"
              }`}
            >
              <p.icon className="size-4" aria-hidden="true" />
            </button>
          </li>
        );
      })}
    </ol>
  );
}

/** A row under the pages: icon, name and key, or the icon alone. */
function Item({
  small,
  name,
  shortcut,
  Icon,
  onClick,
}: {
  small: boolean;
  name: string;
  shortcut?: string;
  Icon: ComponentType<{ className?: string }>;
  onClick: () => void;
}) {
  const keys = shortcut ? ` (${shortcutKeys(shortcut).join("+")})` : "";
  return (
    <button
      type="button"
      onClick={onClick}
      aria-label={small ? name : undefined}
      title={small ? `${name}${keys}` : undefined}
      className={`flex items-center gap-3 rounded-lg py-2 text-mist text-sm hover:bg-raised/50 ${
        small ? "justify-center" : "px-3"
      }`}
    >
      <Icon className="size-4 shrink-0 text-dim" aria-hidden="true" />
      {!small && <span className="flex-1 text-left">{name}</span>}
      {!small && shortcut && <Kbd shortcut={shortcut} />}
    </button>
  );
}
