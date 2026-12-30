import { describe, expect, it } from "vitest";
import { type KeyPlace, type KeyPress, roomKey } from "./roomKeys";

const press = (key: string, over: Partial<KeyPress> = {}): KeyPress => ({
  key,
  ctrlKey: false,
  metaKey: false,
  altKey: false,
  shiftKey: false,
  repeat: false,
  ...over,
});
const at = (over: Partial<KeyPlace> = {}): KeyPlace => ({
  dialog: false,
  typing: false,
  walking: false,
  pressed: false,
  ...over,
});

describe("room keys", () => {
  it("switches full screen, the panels and the bar", () => {
    expect(["f", "F", "F11", "Tab", "F6", "k"].map((k) => roomKey(press(k), at()))).toEqual([
      "full",
      "full",
      "full",
      "panels",
      "bar",
      null,
    ]);
  });

  it("types in a text box: only F11 and F6 still work", () => {
    const typing = at({ typing: true });
    expect(["f", "Tab", "F11", "F6"].map((k) => roomKey(press(k), typing))).toEqual([
      null,
      null,
      "full",
      "bar",
    ]);
  });

  it("leaves Tab to someone walking through the buttons", () => {
    expect(roomKey(press("Tab"), at({ walking: true }))).toBeNull();
    expect(roomKey(press("f"), at({ walking: true }))).toBe("full");
  });

  it("does nothing in a dialog, during a drag, held down or with a modifier", () => {
    for (const key of ["f", "F11", "Tab"]) {
      expect(roomKey(press(key), at({ dialog: true })), key).toBeNull();
      expect(roomKey(press(key), at({ pressed: true })), key).toBeNull();
      expect(roomKey(press(key, { repeat: true }), at()), key).toBeNull();
      expect(roomKey(press(key, { shiftKey: true }), at()), key).toBeNull();
      expect(roomKey(press(key, { ctrlKey: true }), at()), key).toBeNull();
    }
  });
});
