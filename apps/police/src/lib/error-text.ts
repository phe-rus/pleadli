/** What went wrong, in words for the officer: a form's first validation message, or the error's own message. */
export function errorText(error: unknown): string | undefined {
  const issues = (error as { issues?: { message?: string }[] } | null)?.issues
  if (Array.isArray(issues) && issues[0]?.message) return issues[0].message
  if (error instanceof Error && error.message) {
    // A validation error that was turned into text: the same JSON list, read for its first message.
    try {
      const parsed = JSON.parse(error.message) as { message?: string }[]
      if (Array.isArray(parsed) && parsed[0]?.message) return parsed[0].message
    } catch {
      /* ordinary text */
    }
    return error.message
  }
  return undefined
}
