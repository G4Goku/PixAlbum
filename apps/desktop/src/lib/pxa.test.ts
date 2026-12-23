import { describe, expect, it } from "vitest";
import { pxaUrl } from "./pxa";

describe("pxaUrl", () => {
  it("uses the form each platform's webview expects", () => {
    expect(pxaUrl("t", 42, "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Edg/140")).toBe(
      "http://pxa.localhost/t/42",
    );
    expect(pxaUrl("p", 7, "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_0) AppleWebKit")).toBe(
      "pxa://localhost/p/7",
    );
  });
});
