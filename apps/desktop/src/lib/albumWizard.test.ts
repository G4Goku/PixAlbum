import type { EventType, Preset_Serialize as Preset } from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import {
  albumName,
  canContinue,
  DEFAULT_SPREADS,
  type Draft,
  EMPTY_DRAFT,
  filterEvents,
  nextStep,
  prevStep,
  toSpec,
} from "./albumWizard";

const events: EventType[] = [
  { id: "wedding-kerala", group: "Weddings", name: "Hindu wedding, Kerala", creative: true },
  { id: "wedding-christian", group: "Weddings", name: "Christian wedding", creative: true },
  { id: "birthday-first", group: "Family", name: "First birthday", creative: false },
  { id: "other", group: "Other", name: "Other event", creative: false },
];

const preset = { id: "square-12", name: "12 × 12 square" } as Preset;

describe("New album wizard", () => {
  it("walks event, size, style, start", () => {
    expect(nextStep("event")).toBe("size");
    expect(nextStep("size")).toBe("style");
    expect(nextStep("style")).toBe("start");
    expect(nextStep("start")).toBeNull();
    expect(prevStep("size")).toBe("event");
    expect(prevStep("event")).toBeNull();
  });

  it("continues only when the step is answered", () => {
    expect(canContinue("event", EMPTY_DRAFT)).toBe(false);
    expect(canContinue("event", { ...EMPTY_DRAFT, event: "other" })).toBe(true);
    expect(canContinue("size", { ...EMPTY_DRAFT, preset })).toBe(true);
    expect(canContinue("size", EMPTY_DRAFT)).toBe(false);
    expect(canContinue("style", { ...EMPTY_DRAFT, style: "editorial" })).toBe(true);
    expect(canContinue("start", EMPTY_DRAFT)).toBe(true);
    expect(canContinue("start", { ...EMPTY_DRAFT, spreads: 0 })).toBe(false);
    expect(canContinue("start", { ...EMPTY_DRAFT, spreads: 2.5 })).toBe(false);
    expect(canContinue("start", { ...EMPTY_DRAFT, spreads: 101 })).toBe(false);
    expect(canContinue("start", { ...EMPTY_DRAFT, spreads: 0, start: "build" })).toBe(true);
  });

  it("names the album after the event until a name is typed", () => {
    const draft: Draft = { ...EMPTY_DRAFT, event: "wedding-kerala" };
    expect(albumName(draft, events)).toBe("Hindu wedding, Kerala album");
    expect(albumName({ ...draft, name: "  Anu & Rahul  " }, events)).toBe("Anu & Rahul");
    expect(albumName(EMPTY_DRAFT, events)).toBe("New album");
  });

  it("builds the album only when every step is done", () => {
    const draft: Draft = { ...EMPTY_DRAFT, event: "birthday-first", preset };
    expect(toSpec(draft, events)).toBeNull();
    expect(toSpec({ ...draft, style: "playful" }, events)).toEqual({
      name: "First birthday album",
      event: "birthday-first",
      style: "playful",
      preset,
      spreads: DEFAULT_SPREADS,
    });
    const built = toSpec({ ...draft, style: "playful", start: "build" }, events);
    expect(built?.spreads).toBe(1);
  });

  it("filters events by name or group and keeps the groups in order", () => {
    expect(filterEvents(events, "").map(([g, list]) => [g, list.length])).toEqual([
      ["Weddings", 2],
      ["Family", 1],
      ["Other", 1],
    ]);
    expect(filterEvents(events, "WEDD").map(([g]) => g)).toEqual(["Weddings"]);
    expect(filterEvents(events, "family")[0]?.[1].map((e) => e.id)).toEqual(["birthday-first"]);
    expect(filterEvents(events, "zzz")).toEqual([]);
  });
});
