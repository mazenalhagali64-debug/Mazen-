import test from 'node:test'
import assert from 'node:assert/strict'
import { useSqliteAuthState } from '@whiskeysockets/baileys'

test('Baileys SQLite auth adapter opens and persists credentials in memory', async () => {
  const auth = await useSqliteAuthState({ dbPath: ':memory:', driver: 'node:sqlite' })
  try {
    assert.equal(auth.state.creds.registered, false)
    await auth.saveCreds()
    assert.equal(typeof auth.state.keys.get, 'function')
    assert.equal(typeof auth.state.keys.set, 'function')
  } finally {
    auth.close()
  }
})
