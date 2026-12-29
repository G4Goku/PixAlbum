import type { AppInfo } from "@pixalbum/bindings";
import { X } from "lucide-react";
import { useEffect, useRef } from "react";
import { type Density, useUi } from "../store/ui";
import { ClaudeCodeSetting } from "./ClaudeCodeSetting";
import { FontsSetting } from "./FontsSetting";
import { StudioSetting } from "./StudioSetting";
import { XmpSetting } from "./XmpSetting";

const DENSITIES: { id: Density; label: string }[] = [
  { id: "comfortable", label: "Comfortable" },
  { id: "compact", label: "Compact" },
];

export function SettingsDialog({
  info,
  onOpenLogs,
}: {
  info: AppInfo | null;
  onOpenLogs: () => void;
}) {
  const open = useUi((s) => s.settingsOpen);
  const setOpen = useUi((s) => s.setSettingsOpen);
  const density = useUi((s) => s.density);
  const setDensity = useUi((s) => s.setDensity);
  const ref = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    if (open && !dialog.open) dialog.showModal();
    if (!open && dialog.open) dialog.close();
  }, [open]);

  return (
    <dialog
      ref={ref}
      onClose={() => setOpen(false)}
      aria-labelledby="settings-title"
      className="mx-auto mt-[6vh] max-h-[88vh] w-[min(30rem,92vw)] overflow-y-auto rounded-xl border border-line bg-raised p-0 text-ink shadow-[0_24px_64px_rgba(0,0,0,0.55)] backdrop:bg-black/55"
    >
      <header className="flex items-center justify-between border-line border-b px-5 py-4">
        <h2 id="settings-title" className="font-semibold text-base">
          Settings
        </h2>
        <button
          type="button"
          onClick={() => setOpen(false)}
          aria-label="Close settings"
          className="rounded-md p-1 text-dim hover:bg-line/60 hover:text-ink"
        >
          <X className="size-4" aria-hidden="true" />
        </button>
      </header>

      <div className="flex flex-col gap-6 px-5 py-5">
        <fieldset>
          <legend className="font-medium text-sm">Interface density</legend>
          <p className="mt-0.5 text-dim text-xs">Compact fits more photos on screen.</p>
          <div className="mt-3 inline-flex rounded-lg border border-line bg-canvas/60 p-0.5">
            {DENSITIES.map((d) => (
              <label key={d.id} className="cursor-default">
                <input
                  type="radio"
                  name="density"
                  value={d.id}
                  checked={density === d.id}
                  onChange={() => setDensity(d.id)}
                  className="peer sr-only"
                />
                <span className="block rounded-md px-3.5 py-1.5 text-mist text-sm peer-checked:bg-line peer-checked:text-ink peer-focus-visible:outline-2 peer-focus-visible:outline-gold">
                  {d.label}
                </span>
              </label>
            ))}
          </div>
        </fieldset>

        <XmpSetting open={open} />

        <StudioSetting open={open} />

        <FontsSetting open={open} />

        <ClaudeCodeSetting open={open} />

        <section>
          <h3 className="font-medium text-sm">Logs</h3>
          <p className="mt-0.5 text-dim text-xs">
            Log files help when something goes wrong. They stay on this computer.
          </p>
          <button
            type="button"
            onClick={onOpenLogs}
            className="mt-3 rounded-lg border border-line px-3.5 py-1.5 text-mist text-sm hover:bg-line/50 hover:text-ink"
          >
            Open log folder
          </button>
        </section>

        <section className="border-line border-t pt-4 text-dim text-xs">
          {info ? `PixAlbum ${info.version} (${info.profile} build)` : "PixAlbum, browser preview"}
        </section>
      </div>
    </dialog>
  );
}
