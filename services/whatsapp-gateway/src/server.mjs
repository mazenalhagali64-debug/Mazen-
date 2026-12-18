import http from 'node:http'
import os from 'node:os'
import path from 'node:path'
import fs from 'node:fs/promises'
import { timingSafeEqual } from 'node:crypto'
import QRCode from 'qrcode'
import makeWASocket, { DisconnectReason, useSqliteAuthState } from '@whiskeysockets/baileys'
import { safeTokenMatch } from './security.mjs'

const PORT = Number(process.env.PORT || 8787)
const HOST = process.env.HOST || '0.0.0.0'
const ADMIN_TOKEN = process.env.GATEWAY_ADMIN_TOKEN || ''
const SESSION_DIR = path.resolve(process.env.SESSION_DIR || '/var/lib/mataemna-whatsapp')
const SESSION_DB = path.resolve(process.env.SESSION_DB_PATH || path.join(SESSION_DIR, 'auth.sqlite'))
const STORAGE_AT_REST = process.env.SESSION_STORAGE_AT_REST || 'unset'

if (!Number.isInteger(PORT) || PORT < 1 || PORT > 65535) throw new Error('PORT is invalid')
if (Buffer.byteLength(ADMIN_TOKEN) < 32) throw new Error('GATEWAY_ADMIN_TOKEN must be at least 32 bytes')
if (STORAGE_AT_REST !== 'encrypted-volume') {
  throw new Error('Refusing to start: mount an encrypted private volume and set SESSION_STORAGE_AT_REST=encrypted-volume')
}
if (!SESSION_DB.startsWith(SESSION_DIR + path.sep)) throw new Error('SESSION_DB_PATH must be inside SESSION_DIR')

await fs.mkdir(SESSION_DIR, { recursive: true, mode: 0o700 })
await fs.chmod(SESSION_DIR, 0o700)
process.umask(0o077)

const auth = await useSqliteAuthState({ dbPath: SESSION_DB, driver: 'node:sqlite' })
let socket = null
let state = auth.state.creds.registered ? 'connecting' : 'disconnected'
let qrValue = null
let qrExpiresAt = 0
let connectedAt = null
let lastError = null
let startPromise = null
let lastPairingStart = 0

function cleanExpiredQr() {
  if (qrValue && Date.now() >= qrExpiresAt) {
    qrValue = null
    qrExpiresAt = 0
  }
}

async function startConnection() {
  if (socket) return
  state = 'connecting'
  lastError = null
  const sock = makeWASocket({
    auth: auth.state,
    printQRInTerminal: false,
    markOnlineOnConnect: false,
    syncFullHistory: false,
    shouldSyncHistoryMessage: () => false
  })
  socket = sock
  sock.ev.on('creds.update', auth.saveCreds)
  sock.ev.on('connection.update', update => {
    if (update.qr) {
      qrValue = update.qr
      qrExpiresAt = Date.now() + 60_000
      state = 'qr_pending'
    }
    if (update.connection === 'open') {
      state = 'connected'
      connectedAt = new Date().toISOString()
      qrValue = null
      qrExpiresAt = 0
    }
    if (update.connection === 'close') {
      const code = update.lastDisconnect?.error?.output?.statusCode
      lastError = code ? String(code) : 'connection_closed'
      socket = null
      qrValue = null
      qrExpiresAt = 0
      state = code === DisconnectReason.loggedOut ? 'logged_out' : 'disconnected'
    }
  })
}

async function json(res, status, body) {
  const data = Buffer.from(JSON.stringify(body))
  res.writeHead(status, {
    'content-type': 'application/json; charset=utf-8',
    'content-length': data.length,
    'cache-control': 'no-store',
    'x-content-type-options': 'nosniff'
  })
  res.end(data)
}

function authorized(req) {
  return safeTokenMatch(req.headers.authorization, ADMIN_TOKEN)
}

const server = http.createServer(async (req, res) => {
  try {
    const url = new URL(req.url || '/', 'http://localhost')
    if (req.method === 'GET' && url.pathname === '/health') {
      return json(res, 200, { ok: true, service: 'mataemna-whatsapp-gateway' })
    }
    if (!authorized(req)) return json(res, 401, { error: 'unauthorized' })

    if (req.method === 'GET' && url.pathname === '/v1/status') {
      cleanExpiredQr()
      return json(res, 200, { state, connectedAt, qrAvailable: Boolean(qrValue), qrExpiresAt: qrValue ? new Date(qrExpiresAt).toISOString() : null, lastError })
    }

    if (req.method === 'POST' && url.pathname === '/v1/pairing/start') {
      if (state === 'connected') return json(res, 409, { error: 'already_connected' })
      if (Date.now() - lastPairingStart < 15_000) return json(res, 429, { error: 'pairing_cooldown' })
      lastPairingStart = Date.now()
      if (!startPromise) {
        startPromise = startConnection().finally(() => { startPromise = null })
      }
      await startPromise
      return json(res, 202, { state, message: 'Pairing started. Poll /v1/status, then request the QR.' })
    }

    if (req.method === 'GET' && url.pathname === '/v1/pairing/qr') {
      cleanExpiredQr()
      if (!qrValue) return json(res, 404, { error: 'qr_not_available_or_expired' })
      const dataUrl = await QRCode.toDataURL(qrValue, { errorCorrectionLevel: 'M', margin: 2, width: 320 })
      return json(res, 200, { qrDataUrl: dataUrl, expiresAt: new Date(qrExpiresAt).toISOString() })
    }

    return json(res, 404, { error: 'not_found' })
  } catch (error) {
    // Never log request headers, QR payloads, OTPs, or Baileys auth state.
    console.error('gateway_request_failed', error instanceof Error ? error.message : 'unknown')
    return json(res, 500, { error: 'internal_error' })
  }
})

server.listen(PORT, HOST, () => {
  console.log('mataemna_whatsapp_gateway_listening', { port: PORT, host: HOST, node: process.version, platform: os.platform() })
  if (auth.state.creds.registered) {
    startConnection().catch(error => {
      state = 'error'
      lastError = 'startup_connection_failed'
      console.error('gateway_startup_connection_failed', error instanceof Error ? error.message : 'unknown')
    })
  }
})

async function shutdown() {
  server.close()
  try { socket?.end(undefined) } catch {}
  try { auth.close() } catch {}
}
process.on('SIGTERM', shutdown)
process.on('SIGINT', shutdown)
