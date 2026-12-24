/** The command as shown: the token cut short, so a shared screen does not give it away. */
export function maskToken(command: string): string {
  return command.replace(/(Bearer )([0-9a-f]{4})[0-9a-f]{8,}([0-9a-f]{4})/, "$1$2…$3");
}

/** What the Library says when Claude Code changed marks. */
export function claudeSaid(message: string): string {
  return `Claude Code: ${message}`;
}

/** What the Design page says when Claude Code changed an album, or opened one to change it. */
export function claudeAlbumNote(
  message: string | null,
  opened: boolean,
  name: string,
): string | null {
  if (message) return claudeSaid(opened ? `${message} in “${name}”` : message);
  return opened ? claudeSaid(`Opened “${name}”`) : null;
}
