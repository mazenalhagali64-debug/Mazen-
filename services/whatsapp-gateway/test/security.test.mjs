import test from 'node:test'
import assert from 'node:assert/strict'
import { safeTokenMatch, isWithinDirectory } from '../src/security.mjs'

test('accepts only the exact bearer token', () => {
  assert.equal(safeTokenMatch('Bearer abcdefghijklmnopqrstuvwxyz123456', 'abcdefghijklmnopqrstuvwxyz123456'), true)
  assert.equal(safeTokenMatch('Bearer wrong-token', 'abcdefghijklmnopqrstuvwxyz123456'), false)
  assert.equal(safeTokenMatch(undefined, 'abcdefghijklmnopqrstuvwxyz123456'), false)
  assert.equal(safeTokenMatch('Basic abc', 'abcdefghijklmnopqrstuvwxyz123456'), false)
})

test('directory guard does not accept sibling paths', () => {
  assert.equal(isWithinDirectory('/data/session/auth.sqlite', '/data/session'), true)
  assert.equal(isWithinDirectory('/data/session-backup/auth.sqlite', '/data/session'), false)
})
