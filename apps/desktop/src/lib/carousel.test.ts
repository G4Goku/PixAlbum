import { describe, expect, it } from "vitest";
import { carouselSpreads, countLine, postCount, slideCount } from "./carousel";

describe("Social carousel", () => {
  it("counts two slides a spread and one for the cover", () => {
    expect(slideCount(9, false)).toBe(18);
    expect(slideCount(9, true)).toBe(19);
  });

  it("cuts posts at twenty slides without splitting a spread", () => {
    expect(postCount(10, false)).toBe(1);
    expect(postCount(9, true)).toBe(1);
    // The cover and ten spreads are 21 slides; the tenth spread starts the next post.
    expect(postCount(10, true)).toBe(2);
    expect(postCount(12, true)).toBe(2);
    expect(postCount(20, true)).toBe(3);
  });

  it("says how many slides and posts there will be", () => {
    expect(countLine(9, true)).toBe("19 slides in one post");
    expect(countLine(13, false)).toBe("26 slides in 2 posts: Instagram takes 20 a post");
  });

  it("keeps the chosen spreads still in the album, in its order", () => {
    expect(carouselSpreads([14, 11, 99], [10, 11, 12, 14])).toEqual([11, 14]);
    expect(carouselSpreads([], [10, 11])).toEqual([10, 11]);
    expect(carouselSpreads([99], [10, 11])).toEqual([10, 11]);
  });
});
