/**
 * An open spread drawn as paper at its true proportions: the pages, the fold of a two-page
 * spread, and the background colour. Content arrives with the spread editor.
 */
export function SpreadShape({
  aspect,
  pages,
  background = "#FFFFFF",
  height,
  muted = false,
}: {
  /** Width over height of the whole spread. */
  aspect: number;
  pages: number;
  background?: string;
  /** In pixels. */
  height: number;
  /** An outline only, for size pickers. */
  muted?: boolean;
}) {
  return (
    <div
      aria-hidden="true"
      className={
        muted
          ? "relative rounded-[2px] border border-mist/50"
          : "relative rounded-[2px] shadow-[0_1px_2px_rgba(0,0,0,0.5),0_6px_18px_rgba(0,0,0,0.35)]"
      }
      style={{
        height,
        width: Math.round(height * aspect),
        background: muted ? undefined : background,
      }}
    >
      {pages === 2 &&
        (muted ? (
          <div className="absolute inset-y-0 left-1/2 border-mist/40 border-l border-dashed" />
        ) : (
          // The lay-flat crease: a soft shadow either side of the fold.
          <div className="absolute inset-y-0 left-1/2 w-6 -translate-x-1/2 bg-[linear-gradient(90deg,transparent,rgba(0,0,0,0.07)_45%,rgba(0,0,0,0.13)_50%,rgba(0,0,0,0.07)_55%,transparent)]" />
        ))}
    </div>
  );
}
