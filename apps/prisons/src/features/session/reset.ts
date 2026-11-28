import type { QueryClient } from '@tanstack/react-query'

/** Facts about the installation that do not depend on who is signed in. The
 * gates in front of the router (recovery, onboarding, sign-in) read them, and
 * a gate whose query has been removed from the cache is never told to fetch
 * again: it would stay on "loading" and draw nothing. So they stay. */
const INSTALLATION_KEYS = new Set(['systemState', 'recovery'])

/** Drops everything an officer's session loaded, so the next officer at this
 * desk never sees the last one's records, then asks the node again for the
 * installation facts the gates need (the sign-in mode may have changed). */
export function forgetOfficerData(queryClient: QueryClient) {
  queryClient.removeQueries({ predicate: (q) => !INSTALLATION_KEYS.has(String(q.queryKey[0])) })
  void queryClient.invalidateQueries({ predicate: (q) => INSTALLATION_KEYS.has(String(q.queryKey[0])) })
}
