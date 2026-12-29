import type { Album_Serialize as Album, Issue_Serialize as Issue } from "@pixalbum/bindings";
import { notApprovedLine } from "../../lib/comments";
import { groupIssues, issueWhat, issueWhere } from "../../lib/exportSettings";

import { useEditor } from "../../store/editor";
import { useElements } from "../../store/elements";
import { useExport } from "../../store/exportPage";
import { useUi } from "../../store/ui";
import { useClientAnswers } from "./useClientAnswers";

/**
 * Opens the editor on the issue's spread (or the cover) with its element selected; the album
 * list for album-wide ones.
 */
function showIssue(album: Album, issue: Issue) {
  useUi.getState().goTo("design");
  const spread = issue.cover
    ? album.cover?.spread
    : issue.spread === null
      ? undefined
      : album.spreads[issue.spread];
  if (!spread) return;
  useEditor.getState().openSpread(spread.id);
  if (issue.element !== null) useElements.getState().select([issue.element]);
}

/** The pages the client has not approved as they are now; it does not stop the export. */
function ClientNote({ album }: { album: Album }) {
  const { got } = useClientAnswers(album.id);
  const cover = album.cover?.spread.id;
  const line = got
    ? notApprovedLine(got.pages, (id) =>
        id === cover ? 0 : album.spreads.findIndex((s) => s.id === id) + 1,
      )
    : "";
  if (!line) return null;
  return <p className="mt-1 text-mist text-xs">{line}</p>;
}

/** What the check found: errors stop the export, warnings are for the designer to judge. */
export function CheckList({ album }: { album: Album }) {
  const issues = useExport((s) => s.issues);
  const checking = useExport((s) => s.checking);
  const check = useExport((s) => s.check);
  if (issues === null) {
    return <p className="text-dim text-sm">{checking ? "Checking the album…" : null}</p>;
  }
  const { errors, warnings } = groupIssues(issues);
  const summary =
    errors.length > 0
      ? `${errors.length === 1 ? "1 problem" : `${errors.length} problems`} to fix before exporting`
      : warnings.length > 0
        ? `Ready to export, with ${warnings.length === 1 ? "1 thing" : `${warnings.length} things`} to look at`
        : "Ready to export: nothing to fix";

  return (
    <section aria-labelledby="check-title">
      <div className="flex items-baseline justify-between gap-4">
        <h2 id="check-title" className="font-medium text-sm">
          <span className={errors.length > 0 ? "text-ember" : "text-ink"}>{summary}</span>
        </h2>
        <button
          type="button"
          onClick={() => void check()}
          disabled={checking}
          className="shrink-0 text-gold text-sm hover:text-sunbeam disabled:opacity-40"
        >
          {checking ? "Checking…" : "Check again"}
        </button>
      </div>
      <ClientNote album={album} />
      {issues.length > 0 && (
        <p className="mt-1 text-dim text-xs">Click one to open it in the editor.</p>
      )}
      <IssueGroup title="Fix before exporting" issues={errors} album={album} error />
      <IssueGroup title="Worth a look" issues={warnings} album={album} />
    </section>
  );
}

function IssueGroup({
  title,
  issues,
  album,
  error = false,
}: {
  title: string;
  issues: readonly Issue[];
  album: Album;
  error?: boolean;
}) {
  if (issues.length === 0) return null;
  return (
    <div className="mt-4">
      <h3 className="text-dim text-xs">{title}</h3>
      <ul className="mt-1.5 divide-y divide-line/50 rounded-lg border border-line/70">
        {issues.map((issue) => (
          <li key={`${issue.spread}-${issue.element}-${issue.photo}-${issue.problem.kind}`}>
            <button
              type="button"
              onClick={() => showIssue(album, issue)}
              className="flex w-full items-baseline gap-3 px-3 py-2 text-left hover:bg-raised/60"
            >
              <span
                aria-hidden="true"
                className={`size-1.5 shrink-0 translate-y-[-0.1rem] rounded-full ${error ? "bg-ember" : "bg-mist/50"}`}
              />
              <span className="w-36 shrink-0 font-medium text-sm">{issueWhere(issue)}</span>
              <span className="text-mist text-sm">{issueWhat(issue)}</span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
