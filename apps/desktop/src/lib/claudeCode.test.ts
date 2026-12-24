import { describe, expect, it } from "vitest";
import { claudeAlbumNote, claudeSaid, maskToken } from "./claudeCode";

describe("Claude Code connection", () => {
  it("shows the command with the token cut short", () => {
    const token = "0123456789abcdef".repeat(4);
    const command = `claude mcp add --transport http --scope user pixalbum http://127.0.0.1:41234/mcp --header "Authorization: Bearer ${token}"`;
    expect(maskToken(command)).toBe(
      'claude mcp add --transport http --scope user pixalbum http://127.0.0.1:41234/mcp --header "Authorization: Bearer 0123…cdef"',
    );
    expect(maskToken("no token here")).toBe("no token here");
  });

  it("names Claude Code in its messages", () => {
    expect(claudeSaid("Picked 3 photos")).toBe("Claude Code: Picked 3 photos");
  });

  it("says what Claude Code did to an album, and when it opened one", () => {
    expect(claudeAlbumNote("Swapped two photos", false, "Wedding")).toBe(
      "Claude Code: Swapped two photos",
    );
    expect(claudeAlbumNote("Built the album", true, "Wedding")).toBe(
      "Claude Code: Built the album in “Wedding”",
    );
    expect(claudeAlbumNote(null, true, "Wedding")).toBe("Claude Code: Opened “Wedding”");
    expect(claudeAlbumNote(null, false, "Wedding")).toBeNull();
  });
});
