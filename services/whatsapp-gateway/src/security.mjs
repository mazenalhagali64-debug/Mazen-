import { timingSafeEqual, createHash } from 'node:crypto'
import path from 'node:path'

export function safeTokenMatch(header, expected) {
  if (typeof header !== 'string' || typeof expected !== 'string') return false
  const prefix = 'Bearer '
  if (!header.startsWith(prefix)) return false
  const actual = Buffer.from(header.slice(prefix.length))
  const wanted = Buffer.from(expected)
  if (actual.length !== wanted.length) {
    timingSafeEqual(createHash('sha256').update(actual).digest(), createHash('sha256').update(wanted).digest())
    return false
  }
  return timingSafeEqual(actual, wanted)
}

export function isWithinDirectory(candidate, parent) {
  const relative = path.relative(path.resolve(parent), path.resolve(candidate))
  return relative !== '' && relative !== '..' && !relative.startsWith('..' + path.sep) && !path.isAbsolute(relative)
}
