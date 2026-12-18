import { timingSafeEqual, createHash } from 'node:crypto'

export function safeTokenMatch(header, expected) {
  if (typeof header !== 'string' || typeof expected !== 'string') return false
  const prefix = 'Bearer '
  if (!header.startsWith(prefix)) return false
  const actual = Buffer.from(header.slice(prefix.length))
  const wanted = Buffer.from(expected)
  if (actual.length !== wanted.length) {
    // Perform a constant-time comparison even for unequal lengths.
    timingSafeEqual(createHash('sha256').update(actual).digest(), createHash('sha256').update(wanted).digest())
    return false
  }
  return timingSafeEqual(actual, wanted)
}

export function isWithinDirectory(candidate, parent) {
  const path = (awaitlessResolve(candidate))
  const root = (awaitlessResolve(parent)).replace(/\\/$/, '')
  return path.startsWith(root + '/')
}

function awaitlessResolve(value) {
  // Paths are normalized by node:path in the server; this helper intentionally
  // avoids accepting a sibling path such as /data/session-backup.
  return value.replaceAll('\\\\', '/').replace(/\\/+/g, '/').replace(/\\/$/, '')
}
