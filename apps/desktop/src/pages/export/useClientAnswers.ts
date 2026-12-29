import { type CommentsView_Serialize as CommentsView, commands } from "@pixalbum/bindings";
import { useEffect, useState } from "react";
import { errorMessage, inApp } from "../../lib/app";
import { useAlbum } from "../../store/album";
import { useComments } from "../../store/comments";

/**
 * The client's answers on an album for the Export page (which may show an album other than the
 * one open in the editor): files, comments and where they stand on each page. Reloads after each
 * import, Claude Code's too, and after each change to the album when it is the open one.
 */
export function useClientAnswers(albumId: string): {
  got: CommentsView | null;
  error: string | null;
} {
  const [got, setGot] = useState<CommentsView | null>(null);
  const [error, setError] = useState<string | null>(null);
  const note = useComments((s) => s.note);
  const revision = useAlbum((s) => (s.view?.album.id === albumId ? s.view.album.revision : 0));

  // biome-ignore lint/correctness/useExhaustiveDependencies: each import sets `note`, each edit `revision`; the answers reload then.
  useEffect(() => {
    if (!inApp) return;
    let live = true;
    commands
      .proofComments(albumId)
      .then((view) => {
        if (live) setGot(view);
      })
      .catch((err: unknown) => {
        if (live) setError(errorMessage(err));
      });
    return () => {
      live = false;
    };
  }, [albumId, note, revision]);

  return { got, error };
}
