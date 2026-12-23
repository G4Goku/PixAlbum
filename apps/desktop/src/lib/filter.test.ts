import { describe, expect, it } from "vitest";
import { buildFilter, chipsEmpty, countLine, NO_CHIPS, toggleLabel } from "./filter";

describe("buildFilter", () => {
  it("is empty with nothing chosen", () => {
    expect(buildFilter(NO_CHIPS, "  ")).toBe("");
    expect(chipsEmpty(NO_CHIPS)).toBe(true);
  });

  it("joins chips and typed text with and", () => {
    expect(buildFilter({ minRating: 3, flag: "pick", labels: [] }, "")).toBe(
      "rating>=3 and flag:pick",
    );
    expect(buildFilter({ ...NO_CHIPS, labels: ["red"] }, "")).toBe("label:red");
    expect(buildFilter({ ...NO_CHIPS, labels: ["red", "green"] }, "camera:z or keyword:x")).toBe(
      "(label:red or label:green) and (camera:z or keyword:x)",
    );
    expect(buildFilter(NO_CHIPS, " keyword:bride ")).toBe("keyword:bride");
  });
});

describe("toggleLabel", () => {
  it("adds in label order and removes", () => {
    let chips = toggleLabel(NO_CHIPS, "blue");
    chips = toggleLabel(chips, "red");
    expect(chips.labels).toEqual(["red", "blue"]);
    expect(toggleLabel(chips, "blue").labels).toEqual(["red"]);
    expect(chipsEmpty(chips)).toBe(false);
  });
});

describe("countLine", () => {
  it("shows the filtered count against the total", () => {
    expect(countLine(1, 1)).toBe("1 photo");
    expect(countLine(2000, 2000)).toBe("2,000 photos");
    expect(countLine(312, 2000)).toBe("312 of 2,000 photos");
  });
});
