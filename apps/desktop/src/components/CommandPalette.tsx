import { Command } from "cmdk";
import { PALETTE_GROUPS, type PaletteCommand } from "../lib/palette";
import { useUi } from "../store/ui";
import { Kbd } from "./Kbd";

export function CommandPalette({ commands }: { commands: PaletteCommand[] }) {
  const open = useUi((s) => s.paletteOpen);
  const setOpen = useUi((s) => s.setPaletteOpen);

  return (
    <Command.Dialog
      open={open}
      onOpenChange={setOpen}
      label="Command palette"
      loop
      overlayClassName="fixed inset-0 z-50 bg-black/55"
      contentClassName="fixed top-[16vh] left-1/2 z-50 w-[min(34rem,92vw)] -translate-x-1/2 overflow-hidden rounded-xl border border-line bg-raised shadow-[0_24px_64px_rgba(0,0,0,0.55)]"
    >
      <Command.Input
        placeholder="Go to a page or run a command"
        className="w-full border-line border-b bg-transparent px-4 py-3.5 text-ink text-sm outline-none placeholder:text-dim"
      />
      <Command.List className="max-h-80 overflow-y-auto p-2">
        <Command.Empty className="px-3 py-6 text-dim text-sm">
          No command matches that.
        </Command.Empty>
        {PALETTE_GROUPS.map((group) => (
          <Command.Group
            key={group}
            heading={group}
            className="[&_[cmdk-group-heading]]:px-3 [&_[cmdk-group-heading]]:pt-2 [&_[cmdk-group-heading]]:pb-1 [&_[cmdk-group-heading]]:text-dim [&_[cmdk-group-heading]]:text-xs"
          >
            {commands
              .filter((c) => c.group === group)
              .map((c) => (
                <Command.Item
                  key={c.id}
                  value={c.label}
                  keywords={c.keywords}
                  onSelect={() => {
                    setOpen(false);
                    c.run();
                  }}
                  className="flex cursor-default items-center justify-between rounded-md px-3 py-2 text-mist text-sm data-[selected=true]:bg-line/60 data-[selected=true]:text-ink"
                >
                  <span>{c.label}</span>
                  {c.shortcut && <Kbd shortcut={c.shortcut} />}
                </Command.Item>
              ))}
          </Command.Group>
        ))}
      </Command.List>
    </Command.Dialog>
  );
}
