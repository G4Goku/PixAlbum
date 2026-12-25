import type { AppInfo } from "@pixalbum/bindings";
import type { ReactNode } from "react";
import { FONT_FAMILIES, LICENCES, REQUIRED_CREDITS } from "../lib/help";
import { useUi } from "../store/ui";
import { Dialog } from "./Dialog";
import { HelpShortcuts } from "./HelpShortcuts";

/** F1: how to start, Claude Code, shortcuts, where files live, and About with the credits. */
export function HelpDialog({ info, onOpenLogs }: { info: AppInfo | null; onOpenLogs: () => void }) {
  const open = useUi((s) => s.helpOpen);
  const setOpen = useUi((s) => s.setHelpOpen);
  return (
    <Dialog open={open} onClose={() => setOpen(false)} title="Help" width="w-[min(46rem,94vw)]">
      <section
        aria-label="Help"
        // biome-ignore lint/a11y/noNoninteractiveTabindex: a scrolling region must take the focus so keyboard users can scroll it; focused on open, the arrows and PageDown work at once.
        tabIndex={0}
        data-autofocus
        className="flex max-h-[72vh] flex-col gap-7 overflow-y-auto px-5 py-5 text-sm focus:outline-none"
      >
        <Section title="Getting started">
          <ol className="list-decimal space-y-1.5 pl-5 text-mist">
            <li>
              <b className="font-medium text-ink">Library:</b> make a project for the event and
              import its photos. PixAlbum reads your originals where they are and never changes
              them.
            </li>
            <li>
              <b className="font-medium text-ink">Cull:</b> PixAlbum checks each photo for soft
              focus, exposure, noise and near-duplicates. Look over a group of suggestions, then
              reject it in one go or pick the best-scored photos (Ctrl+Z undoes either). Stars,
              labels and flags work with the keys below.
            </li>
            <li>
              <b className="font-medium text-ink">Design:</b> New album, then start empty or let
              Auto Build lay out the picks in chapters. Double-click a spread to edit it; a selected
              photo's Adjust panel changes its exposure and colour or gives it a look (import your
              own .cube looks there; remove one from the palette), never the original. For a
              parents' or mini book, copy an album at another size from its card.
            </li>
            <li>
              <b className="font-medium text-ink">Export:</b> check the album for print problems,
              then export print-ready files at full quality.
            </li>
          </ol>
          <p className="mt-2 text-dim text-xs">
            To look around first, choose "Try the sample project" in the Library: 40 generated
            photos and an album made by Auto Build.
          </p>
        </Section>

        <Section title="Designing with Claude Code">
          <p className="text-mist">
            In Settings, under Claude Code, copy the command and run it once in a terminal. Then ask
            Claude Code in your own words, for example "make spread 5 dramatic", or type{" "}
            <code className="text-ink">/mcp__pixalbum__design_album</code> with a brief, or{" "}
            <code className="text-ink">/mcp__pixalbum__review_album</code>. Each change shows here
            as it happens, and Ctrl+Z undoes it one batch at a time.
          </p>
        </Section>

        <Section title="Keyboard shortcuts">
          <HelpShortcuts />
        </Section>

        <Section title="Your files">
          <p className="text-mist">
            A project is one <code className="text-ink">.pxa</code> folder holding its catalog and
            albums; your photos stay where they are. Previews and settings live in the app's data
            folder. If something goes wrong, the logs (with{" "}
            <code className="text-ink">crash.log</code> after a crash) help find out why.
          </p>
          <button
            type="button"
            onClick={onOpenLogs}
            className="mt-3 rounded-lg border border-line px-3 py-1.5 text-mist text-xs hover:bg-line/50 hover:text-ink"
          >
            Open logs
          </button>
        </Section>

        <Section title="About">
          <p className="text-mist">
            {info ? `PixAlbum ${info.version} (${info.profile} build)` : "PixAlbum"}, made for
            designing print albums on your own computer.
          </p>
          <ul className="mt-3 space-y-1 text-dim text-xs">
            {REQUIRED_CREDITS.map((line) => (
              <li key={line}>{line}</li>
            ))}
            <li>Fonts under the SIL Open Font License 1.1: {FONT_FAMILIES.join(", ")}.</li>
            <li>
              Built with {LICENCES.map((l) => `${l.name} (${l.licence})`).join(", ")}, and other
              open-source parts under the MIT, Apache-2.0, BSD, ISC and Zlib licences.
            </li>
          </ul>
        </Section>
      </section>
    </Dialog>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section>
      <h3 className="mb-2 font-medium text-[0.9375rem]">{title}</h3>
      {children}
    </section>
  );
}
