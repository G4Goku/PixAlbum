/** The command as shown: the token cut short, so a shared screen does not give it away. */
export function maskToken(command: string): string {
  return command.replace(/(Bearer )([0-9a-f]{4})[0-9a-f]{8,}([0-9a-f]{4})/, "$1$2…$3");
}

/** What the Library says when Claude Code changed marks. */
export function claudeSaid(message: string): string {
  return `Claude Code: ${message}`;
}
