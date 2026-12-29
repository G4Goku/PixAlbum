import { describe, expect, it } from "vitest";
import { BUILTIN_NOTE, gamutText, MAX_PROOF_WIDTH, MIN_PROOF_WIDTH, proofWidth } from "./proof";
import { compareUrl, proofUrl } from "./pxa";

describe("soft-proof", () => {
  it("asks for widths in steps, within what the app draws", () => {
    expect(proofWidth(900, 2)).toBe(2048);
    expect(proofWidth(1000, 2)).toBe(2048);
    expect(proofWidth(1030, 2)).toBe(2304);
    expect(proofWidth(10, 1)).toBe(MIN_PROOF_WIDTH);
    expect(proofWidth(5000, 2)).toBe(MAX_PROOF_WIDTH);
  });

  it("says how much of the spread can't print", () => {
    expect(gamutText(0, false)).toBe("Every colour on this spread prints as shown.");
    expect(gamutText(0.032, false)).toBe("3.2 % of this spread can't print as shown.");
    expect(gamutText(0.0002, true)).toBe("Under 0.1 % of the cover can't print as shown.");
    expect(BUILTIN_NOTE).toMatch(/lab's profile/);
  });

  it("loads the proof from the app", () => {
    expect(proofUrl(7, "Windows")).toBe("http://pxa.localhost/proof/7");
    expect(proofUrl(7, "Macintosh")).toBe("pxa://localhost/proof/7");
    expect(compareUrl(8, "Windows NT 10.0")).toBe("http://pxa.localhost/compare/8");
  });
});
