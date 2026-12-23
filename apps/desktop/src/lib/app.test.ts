import { describe, expect, it } from "vitest";
import { errorMessage } from "./app";

describe("errorMessage", () => {
  it("reads the message of a Rust IpcError", () => {
    expect(errorMessage({ code: "io", message: "Disk is full" })).toBe("Disk is full");
  });

  it("passes plain strings through", () => {
    expect(errorMessage("window not found")).toBe("window not found");
  });

  it("falls back for anything else", () => {
    expect(errorMessage(undefined)).toMatch(/log file/);
  });
});
