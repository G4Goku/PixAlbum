import type { Element_Serialize as Element } from "@pixalbum/bindings";
import {
  ArrowDown,
  ArrowDownToLine,
  ArrowUp,
  ArrowUpToLine,
  Copy,
  Eye,
  EyeOff,
  Group,
  Lock,
  LockOpen,
  Trash2,
  Ungroup,
} from "lucide-react";
import type { ComponentType } from "react";
import type { Stack } from "../../../lib/editor/align";
import { grouped } from "../../../lib/editor/layers";
import { shortcutKeys } from "../../../lib/shortcuts";
import { deleteSelected, duplicateSelected, restackSelected } from "../../../store/elements";
import { groupSelected, toggleFlag, ungroupSelected } from "../../../store/layers";
import { PanelSection } from "./PanelSection";

type Icon = ComponentType<{ className?: string }>;

const ORDER: { how: Stack; name: string; keys: string; Icon: Icon }[] = [
  { how: "front", name: "Bring to front", keys: "Mod+]", Icon: ArrowUpToLine },
  { how: "forward", name: "Bring forward", keys: "]", Icon: ArrowUp },
  { how: "backward", name: "Send backward", keys: "[", Icon: ArrowDown },
  { how: "back", name: "Send to back", keys: "Mod+[", Icon: ArrowDownToLine },
];

const BUTTON =
  "flex items-center justify-center rounded-lg p-2 text-mist hover:bg-raised hover:text-ink disabled:cursor-not-allowed disabled:opacity-40 disabled:hover:bg-transparent";

const keys = (shortcut: string) => shortcutKeys(shortcut).join("+");

/**
 * Stacking and keeping the selection: front and back, duplicate, delete, group and ungroup,
 * lock and hide.
 */
export function OrderSection({
  elements,
  chosen,
}: {
  elements: readonly Element[];
  chosen: readonly Element[];
}) {
  const none = chosen.length === 0;
  const canGroup =
    grouped(
      elements,
      chosen.map((e) => e.id),
    ) !== null;
  const lock = chosen.some((e) => !e.locked) || none;
  const hide = chosen.some((e) => !e.hidden) || none;
  const tools: { name: string; keys?: string; Icon: Icon; off: boolean; run: () => void }[] = [
    {
      name: "Duplicate",
      keys: "Mod+D",
      Icon: Copy,
      off: none,
      run: () => void duplicateSelected(),
    },
    { name: "Delete", keys: "Del", Icon: Trash2, off: none, run: () => void deleteSelected() },
    { name: "Group", keys: "Mod+G", Icon: Group, off: !canGroup, run: () => void groupSelected() },
    {
      name: "Ungroup",
      keys: "Mod+Shift+G",
      Icon: Ungroup,
      off: !chosen.some((e) => e.group !== null),
      run: () => void ungroupSelected(),
    },
    {
      name: lock ? "Lock" : "Unlock",
      keys: "Mod+Shift+L",
      Icon: lock ? Lock : LockOpen,
      off: none,
      run: () => void toggleFlag("locked"),
    },
    {
      name: hide ? "Hide" : "Show",
      keys: "Mod+Shift+H",
      Icon: hide ? EyeOff : Eye,
      off: none,
      run: () => void toggleFlag("hidden"),
    },
  ];

  return (
    <PanelSection title="Order">
      <div className="grid grid-cols-6">
        {ORDER.map(({ how, name, keys: k, Icon }) => (
          <button
            key={how}
            type="button"
            disabled={none}
            onClick={() => void restackSelected(how)}
            title={`${name} (${keys(k)})`}
            aria-label={name}
            className={BUTTON}
          >
            <Icon className="size-4" aria-hidden="true" />
          </button>
        ))}
        {tools.map(({ name, keys: k, Icon, off, run }) => (
          <button
            key={name}
            type="button"
            disabled={off}
            onClick={run}
            title={k ? `${name} (${keys(k)})` : name}
            aria-label={name}
            className={BUTTON}
          >
            <Icon className="size-4" aria-hidden="true" />
          </button>
        ))}
      </div>
    </PanelSection>
  );
}
