// Bridge to the Rust side. Everything degrades gracefully in a plain browser (`pnpm dev` without Tauri).
import { type AppInfo, commands, type IpcError } from "@pixalbum/bindings";
import { isTauri } from "@tauri-apps/api/core";

export const inApp = isTauri();

export async function loadAppInfo(): Promise<AppInfo | null> {
  return inApp ? commands.appInfo() : null;
}

/** Tells Rust the first frame is painted, so it can close the splash and show this window. */
export function reportReady(): void {
  if (!inApp) return;
  requestAnimationFrame(() => {
    void commands.appReady();
  });
}

/** Returns an error message for the status bar, or null on success. */
export async function openLogFolder(): Promise<string | null> {
  if (!inApp) return "Log files exist only in the desktop app.";
  try {
    await commands.openLogFolder();
    return null;
  } catch (err) {
    return errorMessage(err);
  }
}

/** Writes a performance measurement to the app log. */
export function perfNote(message: string): void {
  if (inApp) void commands.perfNote(message);
}

/** A failed command rejects with the Rust `IpcError` ({ code, message }); anything else is unexpected. */
export function errorMessage(err: unknown): string {
  if (typeof err === "object" && err !== null && "message" in err) {
    return String((err as IpcError).message);
  }
  return typeof err === "string" ? err : "Something went wrong. Details are in the log file.";
}
