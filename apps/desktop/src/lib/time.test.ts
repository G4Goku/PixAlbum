import { describe, expect, it } from "vitest";
import { formatOpened } from "./time";

const now = Date.UTC(2026, 11, 23, 12, 0, 0);

describe("formatOpened", () => {
  it("reads naturally for recent times", () => {
    expect(formatOpened(now - 20_000, now, "en")).toBe("Just now");
    expect(formatOpened(now - 5 * 60_000, now, "en")).toBe("5 minutes ago");
    expect(formatOpened(now - 3 * 3_600_000, now, "en")).toBe("3 hours ago");
    expect(formatOpened(now - 24 * 3_600_000, now, "en")).toBe("yesterday");
    expect(formatOpened(null, now, "en")).toBe("");
  });

  it("falls back to a date after a week", () => {
    expect(formatOpened(Date.UTC(2026, 10, 2, 12), now, "en")).toMatch(/Nov.*2026/);
  });
});
