import type { RecentProject } from "@pixalbum/bindings";
import { BookImage, FolderClosed, X } from "lucide-react";
import { PageHeader } from "../../components/PageHeader";
import { formatOpened } from "../../lib/time";
import { useProject } from "../../store/project";
import { useSample } from "../../store/sample";

/** The Library page with no project open: start a new one, open one, or pick a recent one. */
export function ProjectStart() {
  const recent = useProject((s) => s.recent);
  const busy = useProject((s) => s.busy);
  const error = useProject((s) => s.error);
  const setNewDialogOpen = useProject((s) => s.setNewDialogOpen);
  const pickAndOpen = useProject((s) => s.pickAndOpen);
  const sampleStep = useSample((s) => s.step);
  const openSample = useSample((s) => s.open);
  const blocked = busy || sampleStep !== null;

  return (
    <section aria-labelledby="page-title" className="flex h-full flex-col">
      <PageHeader title="Library" />

      <div className="flex-1 px-8 pt-[11vh] pb-10">
        <div className="max-w-[34rem]">
          <BookImage className="size-7 text-dim" strokeWidth={1.5} aria-hidden="true" />
          <h2 className="mt-5 font-medium text-[1.3125rem] tracking-[-0.01em]">
            Start with a project
          </h2>
          <p className="mt-2 text-[0.9375rem] text-mist leading-relaxed">
            A project holds one event: its photos, your picks and the albums you design. PixAlbum
            reads your originals where they are and never changes them.
          </p>
          <div className="mt-7 flex flex-wrap items-center gap-3">
            <button
              type="button"
              onClick={() => setNewDialogOpen(true)}
              disabled={blocked}
              className="rounded-lg bg-gold px-4 py-2 font-medium text-canvas text-sm hover:bg-sunbeam disabled:opacity-45"
            >
              New project
            </button>
            <button
              type="button"
              onClick={() => void pickAndOpen()}
              disabled={blocked}
              className="rounded-lg border border-line px-4 py-2 text-mist text-sm hover:bg-line/50 hover:text-ink disabled:opacity-45"
            >
              Open project
            </button>
            <button
              type="button"
              onClick={() => void openSample()}
              disabled={blocked}
              className="rounded-lg px-3 py-2 text-mist text-sm underline-offset-4 hover:text-ink hover:underline disabled:opacity-45"
            >
              Try the sample project
            </button>
          </div>
          <p className="mt-3 text-dim text-xs" aria-live="polite">
            {sampleStep
              ? `${sampleStep}…`
              : "The sample: 40 generated photos and an Auto-Built album, in your PixAlbum folder."}
          </p>
          {error && (
            <p role="alert" className="mt-4 text-ember text-sm">
              {error}
            </p>
          )}
        </div>

        {recent.length > 0 && <RecentList items={recent} disabled={blocked} />}
      </div>
    </section>
  );
}

function RecentList({ items, disabled }: { items: RecentProject[]; disabled: boolean }) {
  const open = useProject((s) => s.open);
  const forget = useProject((s) => s.forget);

  return (
    <section aria-labelledby="recent-title" className="mt-12 max-w-[40rem]">
      <h3 id="recent-title" className="font-medium text-mist text-sm">
        Recent projects
      </h3>
      <ul className="mt-3 divide-y divide-line/70 overflow-hidden rounded-lg border border-line bg-panel">
        {items.map((item) => (
          <li key={item.path} className="group flex items-center">
            <button
              type="button"
              onClick={() => void open(item.path)}
              disabled={disabled || !item.exists}
              title={item.path}
              className="flex min-w-0 flex-1 items-center gap-3.5 px-4 py-3 text-left enabled:hover:bg-raised/70"
            >
              <FolderClosed
                className={`size-4 shrink-0 ${item.exists ? "text-dim" : "text-line"}`}
                aria-hidden="true"
              />
              <span className="min-w-0 flex-1">
                <span
                  className={`block truncate font-medium text-sm ${item.exists ? "text-ink" : "text-dim"}`}
                >
                  {item.name}
                </span>
                <span className="block truncate text-dim text-xs">{item.path}</span>
              </span>
              <span className={`shrink-0 text-xs ${item.exists ? "text-dim" : "text-ember"}`}>
                {item.exists ? formatOpened(item.openedMs) : "Folder not found"}
              </span>
            </button>
            <button
              type="button"
              onClick={() => void forget(item.path)}
              disabled={disabled}
              aria-label={`Remove ${item.name} from recent projects`}
              title="Remove from this list (the project folder is kept)"
              className={`mr-2 rounded-md p-1.5 text-dim hover:bg-line/60 hover:text-ink focus-visible:opacity-100 group-hover:opacity-100 ${item.exists ? "opacity-0" : ""}`}
            >
              <X className="size-3.5" aria-hidden="true" />
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
