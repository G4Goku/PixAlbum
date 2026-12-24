import type { AlbumView_Serialize as AlbumView } from "@pixalbum/bindings";
import { beforeEach, describe, expect, it } from "vitest";
import { useAlbum } from "./album";
import { useEditor } from "./editor";

const view = (album: string, spreads: number[]) =>
  ({ album: { id: album, spreads: spreads.map((id) => ({ id })) } }) as unknown as AlbumView;

describe("editor store: the open spread follows the album", () => {
  beforeEach(() => {
    useAlbum.setState({ view: view("a", [1, 2, 3]), selection: [2], cursor: 2, anchor: 2 });
    useEditor.setState({ spreadId: 2, view: null });
  });

  it("falls back to the neighbour when the open spread goes", () => {
    useAlbum.setState({ view: view("a", [1, 3]) });
    expect(useEditor.getState().spreadId).toBe(3);
    expect(useAlbum.getState().selection).toEqual([3]);
  });

  it("keeps the position when every spread was replaced (a rebuild)", () => {
    useAlbum.setState({ view: view("a", [7, 8, 9]) });
    expect(useEditor.getState().spreadId).toBe(8);
    // The store still tells its listeners afterwards: a later message lands.
    useAlbum.getState().say("Claude Code: Rebuilt the spreads");
    expect(useAlbum.getState().message).toBe("Claude Code: Rebuilt the spreads");
  });

  it("closes for another album", () => {
    useAlbum.setState({ view: view("b", [1, 2]) });
    expect(useEditor.getState().spreadId).toBeNull();
  });
});
