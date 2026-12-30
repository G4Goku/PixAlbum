import type { AlbumView_Serialize as AlbumView } from "@pixalbum/bindings";
import { beforeEach, describe, expect, it } from "vitest";
import { useAlbum } from "./album";
import { useEditor } from "./editor";
import { useLayers } from "./layers";
import { remembered, shownPanels, usePanels } from "./panels";
import { useUi } from "./ui";

const ALL = { left: true, right: true, strip: true };
const NONE = { left: false, right: false, strip: false };
const p = () => usePanels.getState();
const shown = () => shownPanels(p());

describe("panels", () => {
  beforeEach(() => {
    useAlbum.setState({
      view: { album: { id: "a", spreads: [{ id: 1, elements: [] }] } } as unknown as AlbumView,
    });
    useUi.setState({ page: "design" });
    useEditor.setState({ spreadId: 1, view: null, size: { w: 0, h: 0 } });
    usePanels.setState({
      full: false,
      inWindow: { shown: ALL, back: ALL },
      inFull: { shown: NONE, back: ALL },
    });
  });

  it("hides all and brings back the ones that were open", () => {
    p().toggle("strip");
    p().toggleAll();
    expect(shown()).toEqual(NONE);
    p().toggleAll();
    expect(shown()).toEqual({ left: true, right: true, strip: false });
  });

  it("brings back every panel when each was closed by hand", () => {
    for (const panel of ["left", "right", "strip"] as const) p().toggle(panel);
    p().toggleAll();
    expect(shown()).toEqual(ALL);
  });

  it("starts full screen empty and finds the window's panels again", () => {
    p().toggle("right");
    const before = shown();
    p().setFull(true);
    expect(shown()).toEqual(NONE);
    p().toggleAll();
    expect(shown()).toEqual(before);
    p().toggle("right");
    p().setFull(false);
    expect(shown()).toEqual(before);
    p().setFull(true);
    expect(shown()).toEqual(NONE);
  });

  it("saves the window's layout only", () => {
    p().setFull(true);
    p().toggle("left");
    expect(remembered(p())).toEqual({ smallMenu: false, inWindow: { shown: ALL, back: ALL } });
  });

  it("ends full screen with the spread or the page, and needs an open spread", () => {
    p().setFull(true);
    useEditor.getState().closeSpread();
    expect(p().full).toBe(false);
    p().setFull(true);
    expect(p().full).toBe(false);
    useEditor.setState({ spreadId: 1 });
    p().setFull(true);
    useUi.getState().goTo("export");
    expect(p().full).toBe(false);
  });

  it("opens a hidden panel when one of its lists is asked for", () => {
    p().setFull(true);
    useLayers.getState().setTab("layers");
    expect(shown()).toEqual({ left: true, right: false, strip: false });
  });

  it("keeps the middle of a zoomed view in the middle as the canvas changes", () => {
    const { setSize } = useEditor.getState();
    setSize({ w: 800, h: 600 });
    useEditor.setState({ view: { zoom: 2, x: 100, y: 50 } });
    setSize({ w: 1000, h: 500 });
    expect(useEditor.getState().view).toEqual({ zoom: 2, x: 200, y: 0 });
  });
});
