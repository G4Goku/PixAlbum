// The New album wizard: event, then size, then style and name, then empty spreads or Auto Build.
import type {
  EventType,
  NewAlbum_Deserialize as NewAlbum,
  Preset_Serialize as Preset,
} from "@pixalbum/bindings";

export const WIZARD_STEPS = ["event", "size", "style", "start"] as const;
export type WizardStep = (typeof WIZARD_STEPS)[number];

export const STEP_TITLES: Record<WizardStep, string> = {
  event: "What is the event?",
  size: "Album size",
  style: "Style and name",
  start: "How to start",
};

/** Empty spreads to design by hand, or Auto Build from the project's photos. */
export type StartWith = "empty" | "build";

/** The catalog's catch-all event. */
export const OTHER_EVENT = "other";

export const DEFAULT_SPREADS = 15;
export const MAX_START_SPREADS = 100;

export interface Draft {
  event: string | null;
  preset: Preset | null;
  spreads: number;
  style: string | null;
  /** What the user typed; empty means the name follows the event. */
  name: string;
  start: StartWith;
}

export const EMPTY_DRAFT: Draft = {
  event: null,
  preset: null,
  spreads: DEFAULT_SPREADS,
  style: null,
  name: "",
  start: "empty",
};

export function spreadsValid(n: number): boolean {
  return Number.isInteger(n) && n >= 1 && n <= MAX_START_SPREADS;
}

export function canContinue(step: WizardStep, draft: Draft): boolean {
  switch (step) {
    case "event":
      return draft.event !== null;
    case "size":
      return draft.preset !== null;
    case "style":
      return draft.style !== null;
    case "start":
      return draft.start === "build" || spreadsValid(draft.spreads);
  }
}

export function nextStep(step: WizardStep): WizardStep | null {
  return WIZARD_STEPS[WIZARD_STEPS.indexOf(step) + 1] ?? null;
}

export function prevStep(step: WizardStep): WizardStep | null {
  return WIZARD_STEPS[WIZARD_STEPS.indexOf(step) - 1] ?? null;
}

/** The name it will get: what was typed, else "<event> album". */
export function albumName(draft: Draft, events: readonly EventType[]): string {
  const typed = draft.name.trim();
  if (typed) return typed;
  const event = events.find((e) => e.id === draft.event);
  return event ? `${event.name} album` : "New album";
}

/** The album to create, once every step is done. Auto Build starts from one spread it replaces. */
export function toSpec(draft: Draft, events: readonly EventType[]): NewAlbum | null {
  if (!WIZARD_STEPS.every((s) => canContinue(s, draft))) return null;
  if (!draft.event || !draft.preset || !draft.style) return null;
  return {
    name: albumName(draft, events),
    event: draft.event,
    style: draft.style,
    preset: draft.preset,
    spreads: draft.start === "build" ? 1 : draft.spreads,
  };
}

/** Events matching `query` (name or group, any case), grouped in catalog order. */
export function filterEvents(events: readonly EventType[], query: string): [string, EventType[]][] {
  const q = query.trim().toLowerCase();
  const groups = new Map<string, EventType[]>();
  for (const e of events) {
    if (q && !e.name.toLowerCase().includes(q) && !e.group.toLowerCase().includes(q)) continue;
    const list = groups.get(e.group) ?? [];
    list.push(e);
    groups.set(e.group, list);
  }
  return [...groups];
}
