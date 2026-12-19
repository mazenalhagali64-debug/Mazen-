import test from 'node:test'
import assert from 'node:assert/strict'
import { mkdtemp, readFile, rm } from 'node:fs/promises'
import os from 'node:os'
import path from 'node:path'
import { randomBytes } from 'node:crypto'
import { useEncryptedAuthState } from '../src/encrypted-auth-state.mjs'

test('encrypts credentials and Signal keys and restores them after restart', async () => {
  const directory = await mkdtemp(path.join(os.tmpdir(), 'mataemna-auth-'))
  const filePath = path.join(directory, 'auth.enc')
  const encryptionKey = randomBytes(32).toString('hex')
  try {
    const first = await useEncryptedAuthState({ filePath, encryptionKey })
    first.state.creds.registered = true
    first.state.creds.advSecretKey = 'test-secret'
    await first.saveCreds()
    await first.state.keys.set({ session: { 'peer.1': Buffer.from('signal-key') }, 'pre-key': { '1': { public: Buffer.from('pub'), private: Buffer.from('priv') } } })
    await first.close()

    const raw = await readFile(filePath, 'utf8')
    assert.equal(raw.includes('test-secret'), false)
    assert.equal(raw.includes('signal-key'), false)
    assert.equal(JSON.parse(raw).algorithm, 'aes-256-gcm')

    const second = await useEncryptedAuthState({ filePath, encryptionKey })
    assert.equal(second.state.creds.registered, true)
    assert.equal(second.state.creds.advSecretKey, 'test-secret')
    const keys = await second.state.keys.get('session', ['peer.1'])
    assert.equal(Buffer.from(keys['peer.1']).toString(), 'signal-key')
    await second.close()
  } finally {
    await rm(directory, { recursive: true, force: true })
  }
})

test('rejects invalid keys and refuses to overwrite data with a wrong key', async () => {
  const directory = await mkdtemp(path.join(os.tmpdir(), 'mataemna-auth-'))
  const filePath = path.join(directory, 'auth.enc')
  try {
    await assert.rejects(() => useEncryptedAuthState({ filePath, encryptionKey: 'short' }), /64 hexadecimal/)
    const first = await useEncryptedAuthState({ filePath, encryptionKey: randomBytes(32).toString('hex') })
    await first.saveCreds()
    await first.close()
    await assert.rejects(() => useEncryptedAuthState({ filePath, encryptionKey: randomBytes(32).toString('hex') }), /refusing to overwrite/)
  } finally {
    await rm(directory, { recursive: true, force: true })
  }
})

test('serializes concurrent credential and key updates without losing either', async () => {
  const directory = await mkdtemp(path.join(os.tmpdir(), 'mataemna-auth-'))
  const filePath = path.join(directory, 'auth.enc')
  const encryptionKey = randomBytes(32).toString('hex')
  try {
    const auth = await useEncryptedAuthState({ filePath, encryptionKey })
    auth.state.creds.registered = true
    await Promise.all([
      auth.saveCreds(),
      auth.state.keys.set({ session: { 'peer.concurrent': Buffer.from('concurrent-key') } })
    ])
    await auth.close()
    const restored = await useEncryptedAuthState({ filePath, encryptionKey })
    assert.equal(restored.state.creds.registered, true)
    const keys = await restored.state.keys.get('session', ['peer.concurrent'])
    assert.equal(Buffer.from(keys['peer.concurrent']).toString(), 'concurrent-key')
    await restored.close()
  } finally {
    await rm(directory, { recursive: true, force: true })
  }
})

test('clearing auth keys waits for queued writes and removes the persisted session', async () => {
  const directory = await mkdtemp(path.join(os.tmpdir(), 'mataemna-auth-'))
  const filePath = path.join(directory, 'auth.enc')
  const encryptionKey = randomBytes(32).toString('hex')
  try {
    const auth = await useEncryptedAuthState({ filePath, encryptionKey })
    auth.state.creds.registered = true
    const pendingSave = auth.saveCreds()
    const pendingKeys = auth.state.keys.set({ session: { 'peer.clear': Buffer.from('remove-me') } })
    await Promise.all([pendingSave, pendingKeys])
    await auth.state.keys.clear()
    await assert.rejects(() => readFile(filePath), { code: 'ENOENT' })
    await auth.close()
  } finally {
    await rm(directory, { recursive: true, force: true })
  }
})
