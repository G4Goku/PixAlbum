import type { ReactNode } from "react";
import type { PageInfo } from "../lib/pages";
import { PageHeader } from "./PageHeader";

/**
 * A workflow page before it has content: what happens here, and the one action that starts it,
 * disabled until there is something to do (`onAction`).
 */
export function EmptyPage({
  page,
  context,
  onAction,
}: {
  page: PageInfo;
  context?: ReactNode;
  onAction?: () => void;
}) {
  const Icon = page.icon;

  return (
    <section aria-labelledby="page-title" className="flex h-full flex-col">
      <PageHeader title={page.label} context={context} />

      <div className="flex-1 px-8 pt-[11vh]">
        <div className="max-w-[34rem]">
          <Icon className="size-7 text-dim" strokeWidth={1.5} aria-hidden="true" />
          <h2 className="mt-5 font-medium text-[1.3125rem] tracking-[-0.01em]">{page.heading}</h2>
          <p className="mt-2 text-[0.9375rem] text-mist leading-relaxed">{page.body}</p>
          <div className="mt-7 flex flex-wrap items-center gap-x-4 gap-y-2">
            <button
              type="button"
              disabled={!onAction}
              onClick={onAction}
              className="rounded-lg bg-gold px-4 py-2 font-medium text-canvas text-sm enabled:hover:bg-sunbeam disabled:cursor-not-allowed disabled:opacity-45"
            >
              {page.action}
            </button>
            <span className="text-dim text-xs">{page.actionNote}</span>
          </div>
        </div>
      </div>
    </section>
  );
}
