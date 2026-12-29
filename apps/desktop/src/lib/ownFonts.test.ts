import { describe, expect, it } from "vitest";
import { addedText, removedText, stylesText } from "./ownFonts";

const added = (over: Partial<Parameters<typeof addedText>[0]>) =>
  addedText({ families: [], variable: [], refused: [], ...over });

describe("texts about the user's own fonts", () => {
  it("names what was added, and keeps what was not", () => {
    expect(added({ families: ["Nila"] })).toEqual({ message: "Added the font Nila", note: null });
    expect(added({ families: ["A", "B", "C", "D", "E"] }).message).toBe(
      "Added the fonts A, B, C and 2 more",
    );
    const none = added({
      refused: ["old.ttc: it is a font collection", "Poppins.ttf: PixAlbum already has Poppins"],
    });
    expect(none.message).toBeNull();
    expect(none.note).toBe(
      "Not added: old.ttc: it is a font collection; Poppins.ttf: PixAlbum already has Poppins.",
    );
  });

  it("says a variable font has one weight", () => {
    expect(added({ families: ["Nila"], variable: ["Nila"] }).note).toBe(
      "Nila is a variable font: only its normal weight is used.",
    );
  });

  it("says which albums keep a removed font", () => {
    expect(removedText("Nila", [])).toBeNull();
    expect(removedText("Nila", ["Anu & Rahul"])).toBe(
      "This project keeps Nila, because Anu & Rahul uses it.",
    );
    expect(removedText("Nila", ["A", "B"])).toContain("A, B use it");
  });

  it("lists a family's styles, not one standing in for the plain one", () => {
    const entry = (files: Record<string, string>) => ({ family: "Nila", inApp: true, files });
    expect(stylesText(entry({ "400": "a.ttf" }))).toBe("Regular");
    expect(stylesText(entry({ "400": "a.ttf", "700": "b.ttf", "700i": "c.ttf" }))).toBe(
      "Regular, Bold, Bold Italic",
    );
    expect(stylesText(entry({ "400": "b.ttf", "700": "b.ttf" }))).toBe("Regular");
  });
});
