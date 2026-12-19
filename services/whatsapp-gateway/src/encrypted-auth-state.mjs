import { createCipheriv, createDecipheriv, randomBytes } from 'node:crypto'
import fs from 'node:fs/promises'
import path from 'node:path'
import { BufferJSON, initAuthCreds, proto } from '@whiskeysockets/baileys'

const FORMAT_VERSION = 1

function parseKey(value) {
  if (typeof value !== 'string' || !/^[a-fA-F0-9]{64}$/.test(value)) {
    throw new Error('SESSION_ENCRYPTION_KEY must be exactly 64 hexadecimal characters (32 bytes)')
  }
  return Buffer.from(value, 'hex')
}

function encrypt(value, key) {
  const iv = randomBytes(12)
  const cipher = createCipheriv('aes-256-gcm', key, iv)
  const plaintext = Buffer.from(JSON.stringify(value, BufferJSON.replacer))
  const ciphertext = Buffer.concat([cipher.update(plaintext), cipher.final()])
  return JSON.stringify({
    version: FORMAT_VERSION,
    algorithm: 'aes-256-gcm',
    iv: iv.toString('base64'),
    tag: cipher.getAuthTag().toString('base64'),
    data: ciphertext.toString('base64')
  })
}

function decrypt(serialized, key) {
  const envelope = JSON.parse(serialized)
  if (envelope.version !== FORMAT_VERSION || envelope.algorithm !== 'aes-256-gcm') {
    throw new Error('Unsupported encrypted auth-state format')
  }
  const decipher = createDecipheriv('aes-256-gcm', key, Buffer.from(envelope.iv, 'base64'))
  decipher.setAuthTag(Buffer.from(envelope.tag, 'base64'))
  const plaintext = Buffer.concat([
    decipher.update(Buffer.from(envelope.data, 'base64')),
    decipher.final()
  ])
  return JSON.parse(plaintext.toString('utf8'), BufferJSON.reviver)
}

export async function useEncryptedAuthState({ filePath, encryptionKey }) {
  const key = parseKey(encryptionKey)
  const absolutePath = path.resolve(filePath)
  const directory = path.dirname(absolutePath)
  await fs.mkdir(directory, { recursive: true, mode: 0o700 })
  await fs.chmod(directory, 0o700)

  let stored = { creds: null, keys: {} }
  try {
    stored = decrypt(await fs.readFile(absolutePath, 'utf8'), key)
    if (!stored || typeof stored !== 'object' || !stored.keys || typeof stored.keys !== 'object') {
      throw new Error('Encrypted auth-state payload is invalid')
    }
  } catch (error) {
    if (error?.code !== 'ENOENT') throw new Error('Unable to decrypt WhatsApp auth state; refusing to overwrite it')
  }

  const creds = stored.creds || initAuthCreds()
  const keysData = stored.keys || {}
  let writeQueue = Promise.resolve()

  const persist = () => {
    const operation = writeQueue.then(async () => {
      // Snapshot only when this queued write starts, so concurrent key/credential
      // updates cannot persist an older in-memory state over a newer one.
      const snapshot = JSON.parse(JSON.stringify({ creds, keys: keysData }, BufferJSON.replacer), BufferJSON.reviver)
      const tempPath = `${absolutePath}.${process.pid}.${randomBytes(6).toString('hex')}.tmp`
      try {
        await fs.writeFile(tempPath, encrypt(snapshot, key), { mode: 0o600, flag: 'wx' })
        await fs.chmod(tempPath, 0o600)
        await fs.rename(tempPath, absolutePath)
        await fs.chmod(absolutePath, 0o600)
      } catch (error) {
        await fs.rm(tempPath, { force: true }).catch(() => {})
        throw error
      }
    })
    writeQueue = operation.catch(() => {})
    return operation
  }

  const state = {
    creds,
    keys: {
      get: async (type, ids) => {
        const category = keysData[type] || {}
        const result = {}
        for (const id of ids) {
          const value = category[id]
          if (value !== undefined && value !== null) {
            result[id] = type === 'app-state-sync-key'
              ? proto.Message.AppStateSyncKeyData.fromObject(value)
              : value
          }
        }
        return result
      },
      set: async data => {
        for (const [type, entries] of Object.entries(data)) {
          keysData[type] ||= {}
          for (const [id, value] of Object.entries(entries || {})) {
            if (value == null) delete keysData[type][id]
            else keysData[type][id] = value
          }
          if (Object.keys(keysData[type]).length === 0) delete keysData[type]
        }
        await persist()
      },
      clear: async () => {
        const operation = writeQueue.then(async () => {
          for (const type of Object.keys(keysData)) delete keysData[type]
          await fs.rm(absolutePath, { force: true })
        })
        writeQueue = operation.catch(() => {})
        return operation
      }
    }
  }

  return {
    state,
    saveCreds: persist,
    close: async () => { await writeQueue }
  }
}
