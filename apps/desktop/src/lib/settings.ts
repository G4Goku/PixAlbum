import { commands, type Settings_Serialize as Settings } from "@pixalbum/bindings";

/** Saves a change to some settings, keeping the others as saved; returns them as saved (tidied). */
export async function changeSettings(patch: Partial<Settings>): Promise<Settings> {
  await commands.settingsSet({ ...(await commands.settingsGet()), ...patch });
  return commands.settingsGet();
}
