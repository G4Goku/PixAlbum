import { afterEach, describe, expect, it } from "vitest";
import {
  faceStyle,
  filesFor,
  fontFamily,
  fontStack,
  resolveFamily,
  setOwnFonts,
  textFaces,
} from "../src/fonts";

const nila = { family: "Nila", files: { "400": "nila-1.ttf", "700": "nila-bold-1.ttf" } };
const text = (font: string, weight = 400, italic = false) => ({
  text: "Our day",
  font,
  weight,
  italic,
});

describe("the user's own fonts", () => {
  afterEach(() => setOwnFonts([]));

  it("draw in the default until they are there", () => {
    expect(fontFamily("Nila")).toBeUndefined();
    expect(resolveFamily("Nila").family).toBe("Poppins");
    setOwnFonts([nila]);
    expect(resolveFamily("Nila").family).toBe("Nila");
    expect(fontStack("Nila").at(-1)).toBe("Poppins");
  });

  it("are found by file, each style under its own name", () => {
    setOwnFonts([nila]);
    expect(textFaces("Nila", 400, false).families[0]).toBe("nila-1.ttf");
    const bold = textFaces("Nila", 700, true);
    expect(bold.families[0]).toBe("nila-bold-1.ttf");
    expect(bold.face).toEqual({ key: "700", weight: 700, italic: false });
    expect(textFaces("Lora", 700, false).families[0]).toBe("Lora");
  });

  it("load with the default font beside them", () => {
    setOwnFonts([nila]);
    expect(filesFor(text("Nila", 700))).toEqual(["nila-bold-1.ttf", "poppins/Poppins-Bold.ttf"]);
  });

  it("never take the place of a bundled family", () => {
    setOwnFonts([{ family: "Lora", files: { "400": "mine.ttf" } }]);
    expect(resolveFamily("Lora").group).toBe("serif");
    expect(faceStyle(resolveFamily("Lora"), 700, true).key).toBe("700i");
  });
});
