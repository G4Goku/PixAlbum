import { commands, type NameMatch } from "@pixalbum/bindings";
import { useEffect, useRef, useState } from "react";
import { Dialog } from "../../components/Dialog";
import { errorMessage, inApp } from "../../lib/app";
import { useMarks } from "../../store/marks";
import { usePhotos } from "../../store/photos";
import { useUi } from "../../store/ui";

/** How many unmatched names to spell out before "and N more". */
const SHOW_NAMES = 12;

/** Select the photos a client picked, from a pasted list of file names. */
export function ClientListDialog() {
  const open = useUi((s) => s.libraryDialog === "names");
  return (
    <Dialog
      open={open}
      onClose={() => useUi.getState().setLibraryDialog(null)}
      title="Select from a list of file names"
      width="w-[min(38rem,94vw)]"
    >
      <ClientList />
    </Dialog>
  );
}

function ClientList() {
  const [text, setText] = useState("");
  const [keyword, setKeyword] = useState("");
  const [match, setMatch] = useState<NameMatch | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const box = useRef<HTMLTextAreaElement>(null);

  // Ready to paste as soon as the dialog opens. A frame later, because opening the dialog
  // focuses its Close button.
  useEffect(() => {
    const frame = requestAnimationFrame(() => box.current?.focus());
    return () => cancelAnimationFrame(frame);
  }, []);

  // Match as the person types or pastes, a moment after they stop.
  useEffect(() => {
    if (!inApp || text.trim() === "") {
      setMatch(null);
      return;
    }
    let stale = false;
    const timer = setTimeout(() => {
      commands
        .photosMatchNames(text)
        .then((m) => {
          if (!stale) {
            setMatch(m);
            setError(null);
          }
        })
        .catch((err: unknown) => {
          if (!stale) setError(errorMessage(err));
        });
    }, 250);
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  }, [text]);

  const apply = async (pick: boolean) => {
    if (!match || match.ids.length === 0) return;
    setBusy(true);
    try {
      const ids = [...match.ids];
      const tag = keyword.trim();
      if (tag) await commands.photosAddKeyword(ids, tag);
      const selected = await usePhotos.getState().selectIds(ids);
      const marks = useMarks.getState();
      if (pick) await marks.markIds(ids, { flag: 1 });
      else marks.say(selected === 1 ? "Selected 1 photo" : `Selected ${selected} photos`);
      useUi.getState().setLibraryDialog(null);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  };

  const found = match?.ids.length ?? 0;
  return (
    <div className="flex flex-col gap-4 px-5 py-5">
      <label className="block">
        <span className="text-dim text-sm">
          Paste the names a client picked, from an email or a gallery export. Any separator works;
          folders and extensions are ignored, and a number alone (0401) finds names ending in it.
        </span>
        <textarea
          ref={box}
          value={text}
          onChange={(e) => setText(e.target.value)}
          rows={7}
          spellCheck={false}
          placeholder={"IMG_0401.jpg, IMG_0412.jpg\nDSC_2210"}
          className="mt-2 w-full resize-y rounded-lg border border-line bg-canvas px-3 py-2 font-mono text-ink text-xs focus:border-gold focus:outline-none"
        />
      </label>

      {match && <Summary match={match} />}

      <label className="flex items-center gap-3 text-sm">
        <span className="shrink-0 text-mist">Also add keyword</span>
        <input
          value={keyword}
          onChange={(e) => setKeyword(e.target.value)}
          placeholder="Client picks"
          className="min-w-0 flex-1 rounded-md border border-line bg-canvas px-2 py-1 text-ink focus:border-gold focus:outline-none"
        />
      </label>

      {error && (
        <p role="alert" className="text-ember text-sm">
          {error}
        </p>
      )}

      <div className="flex justify-end gap-2">
        <button
          type="button"
          onClick={() => void apply(false)}
          disabled={found === 0 || busy}
          className="rounded-lg border border-line px-3.5 py-1.5 text-mist text-sm hover:bg-line/50 hover:text-ink disabled:opacity-45"
        >
          Select {found > 0 ? found : ""}
        </button>
        <button
          type="button"
          onClick={() => void apply(true)}
          disabled={found === 0 || busy}
          className="rounded-lg bg-gold px-3.5 py-1.5 font-medium text-canvas text-sm hover:bg-sunbeam disabled:opacity-45"
        >
          Select and pick
        </button>
      </div>
    </div>
  );
}

function Summary({ match }: { match: NameMatch }) {
  const photos = match.ids.length === 1 ? "1 photo" : `${match.ids.length} photos`;
  const names = match.asked === 1 ? "1 name" : `${match.asked} names`;
  return (
    <div role="status" className="flex flex-col gap-1.5 text-sm">
      <p className="text-ink">
        Found {photos} for {match.found} of {names}.
      </p>
      {match.notFound.length > 0 && (
        <p className="text-ember text-xs">Not found: {listed(match.notFound)}</p>
      )}
      {match.repeated.length > 0 && (
        <p className="text-dim text-xs">
          More than one photo has {match.repeated.length === 1 ? "this name" : "these names"}{" "}
          (another camera or folder): {listed(match.repeated)}. All of them are included.
        </p>
      )}
    </div>
  );
}

function listed(names: readonly string[]): string {
  const shown = names.slice(0, SHOW_NAMES).join(", ");
  const more = names.length - SHOW_NAMES;
  return more > 0 ? `${shown} and ${more} more` : shown;
}
