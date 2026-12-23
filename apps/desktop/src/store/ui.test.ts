import { beforeEach, describe, expect, it } from "vitest";
import { useUi } from "./ui";

describe("ui store", () => {
  beforeEach(() => {
    useUi.setState({ page: "library", paletteOpen: false, settingsOpen: false });
  });

  it("goTo switches the page and closes the palette", () => {
    useUi.setState({ paletteOpen: true });
    useUi.getState().goTo("design");
    expect(useUi.getState().page).toBe("design");
    expect(useUi.getState().paletteOpen).toBe(false);
  });

  it("opening settings closes the palette", () => {
    useUi.setState({ paletteOpen: true });
    useUi.getState().setSettingsOpen(true);
    expect(useUi.getState().settingsOpen).toBe(true);
    expect(useUi.getState().paletteOpen).toBe(false);
  });
});
