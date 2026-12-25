import type { PhotoColumns } from "@pixalbum/bindings";
import { beforeEach, describe, expect, it } from "vitest";
import { usePhotos } from "./photos";

const list = (state: number[]) =>
  ({ ids: state.map((_, i) => i + 1), state }) as unknown as PhotoColumns;

describe("photos store: previews ready", () => {
  beforeEach(() => {
    usePhotos.setState({
      project: "p",
      list: list([0, 3]),
      index: new Map([
        [1, 0],
        [2, 1],
      ]),
      remade: 0,
    });
  });

  it("marks new previews ready without asking images to try again", () => {
    usePhotos.getState().previewsReady("p", [1]);
    expect(usePhotos.getState().list?.state).toEqual([3, 3]);
    expect(usePhotos.getState().remade).toBe(0);
  });

  it("asks images to try again when a ready photo was made again", () => {
    usePhotos.getState().previewsReady("p", [2]);
    expect(usePhotos.getState().remade).toBe(1);
  });

  it("ignores another project", () => {
    usePhotos.getState().previewsReady("q", [1, 2]);
    expect(usePhotos.getState().list?.state).toEqual([0, 3]);
    expect(usePhotos.getState().remade).toBe(0);
  });
});

describe("photos store: scope", () => {
  it("keeps the Cull bucket's filter until the page changes it", () => {
    usePhotos.setState({ scope: "" });
    usePhotos.getState().setScope("issue:soft and flag:none");
    expect(usePhotos.getState().scope).toBe("issue:soft and flag:none");
    // Opening the same project again keeps it; the Library clears it itself.
    usePhotos.getState().openProject("p");
    expect(usePhotos.getState().scope).toBe("issue:soft and flag:none");
    usePhotos.getState().setScope("");
    expect(usePhotos.getState().scope).toBe("");
  });
});
