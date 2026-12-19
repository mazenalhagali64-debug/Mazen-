import http from 'node:http'
import os from 'node:os'
import path from 'node:path'
import fs from 'node:fs/promises'
import QRCode from 'qrcode'
import makeWASocket, { DisconnectReason } from '@whiskeysockets/baileys'
import { safeTokenMatch, isWithinDirectory } from './security.mjs'
import { createOtpDelivery } from './otp-delivery.mjs'
import { createSharedNonceStore } from './shared-nonce-store.mjs'
import { useEncryptedAuthState } from './encrypted-auth-state.mjs'

const PORT = Number(process.env.PORT || 8787)
const HOST = process.env.HOST || '0.0.0.0'
const ADMIN_TOKEN = process.env.GATEWAY_ADMIN_TOKEN || ''
const SESSION_DIR = path.resolve(process.env.SESSION_DIR || '/var/lib/mataemna-whatsapp')
const SESSION_FILE = path.resolve(process.env.SESSION_FILE_PATH || path.join(SESSION_DIR, 'auth-state.enc'))
const SESSION_ENCRYPTION_KEY = process.env.SESSION_ENCRYPTION_KEY || ''
const OTP_BEARER_SECRET = process.env.GATEWAY_OTP_BEARER_SECRET || ''
const OTP_HMAC_SECRET = process.env.GATEWAY_OTP_HMAC_SECRET || ''

if (!Number.isInteger(PORT) || PORT < 1 || PORT > 65535) throw new Error('PORT is invalid')
if (Buffer.byteLength(ADMIN_TOKEN) < 32) throw new Error('GATEWAY_ADMIN_TOKEN must be at least 32 bytes')
if (!isWithinDirectory(SESSION_FILE, SESSION_DIR)) throw new Error('SESSION_FILE_PATH must be inside SESSION_DIR')

await fs.mkdir(SESSION_DIR, { recursive: true, mode: 0o700 })
await fs.chmod(SESSION_DIR, 0o700)
process.umask(0o077)

const auth = await useEncryptedAuthState({ filePath: SESSION_FILE, encryptionKey: SESSION_ENCRYPTION_KEY })
let socket = null
let state = auth.state.creds.registered ? 'connecting' : 'disconnected'
let qrValue = null
let qrExpiresAt = 0
let connectedAt = null
let lastError = null
let startPromise = null
let lastPairingStart = 0
let reconnectTimer = null
let reconnectAttempts = 0
const otpDelivery = OTP_BEARER_SECRET && OTP_HMAC_SECRET ? createOtpDelivery({
  bearerSecret: OTP_BEARER_SECRET,
  hmacSecret: OTP_HMAC_SECRET,
  nonceStore: createSharedNonceStore(),
  provider: {
    async sendVerificationMessage({ phoneE164, code }) {
      if (!socket || state !== 'connected') throw new Error('provider_not_connected')
      const jid = `${phoneE164.slice(1)}@s.whatsapp.net`
      const sent = await socket.sendMessage(jid, { text: `رمز التحقق الخاص بك: ${code}\\nلا تشارك هذا الرمز مع أي شخص.` })
      return { providerMessageId: sent?.key?.id || 'accepted' }
    }
  }
}) : null
let shuttingDown = false
const requestEvents = new Map()

function allowRequest(ip, pathname) {
  const now = Date.now()
  const limit = pathname === '/health' ? 60 : (pathname.startsWith('/v1/pairing/') ? 20 : 120)
  const key = ip + '|all'
  const events = (requestEvents.get(key) || []).filter(at => at > now - 60_000)
  if (events.length >= limit) { requestEvents.set(key, events); return false }
  events.push(now)
  requestEvents.set(key, events)
  if (requestEvents.size > 10_000) {
    for (const [k, values] of requestEvents) if (!values.length || values[values.length - 1] <= now - 60_000) requestEvents.delete(k)
  }
  return true
}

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
      reconnectAttempts = 0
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
      if (code !== DisconnectReason.loggedOut && !shuttingDown && !reconnectTimer) {
        const delay = Math.min(30_000, 1_000 * (2 ** Math.min(reconnectAttempts, 5)))
        reconnectAttempts += 1
        reconnectTimer = setTimeout(() => {
          reconnectTimer = null
          startConnection().catch(error => {
            state = 'error'
            lastError = 'reconnect_failed'
            console.error('gateway_reconnect_failed', error instanceof Error ? error.message : 'unknown')
            if (!shuttingDown && !reconnectTimer) {
              reconnectTimer = setTimeout(() => {
                reconnectTimer = null
                startConnection().catch(() => { state = 'error'; lastError = 'reconnect_failed' })
              }, 30_000)
              reconnectTimer.unref?.()
            }
          })
        }, delay)
        reconnectTimer.unref?.()
      }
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
    const requestIp = req.socket.remoteAddress || 'unknown'
    if (!allowRequest(requestIp, url.pathname)) return json(res, 429, { error: 'rate_limited' })
    if (req.method === 'GET' && url.pathname === '/health') {
      return json(res, 200, { ok: true, service: 'mataemna-whatsapp-gateway' })
    }
    if (req.method === 'POST' && url.pathname === '/v1/messages/otp') {
      if (!otpDelivery) return json(res, 503, { error: 'otp_delivery_not_configured' })
      let rawBody = ''
      for await (const chunk of req) {
        rawBody += chunk.toString('utf8')
        if (Buffer.byteLength(rawBody) > 4096) return json(res, 413, { error: 'payload_too_large' })
      }
      const result = await otpDelivery({
        method: req.method,
        path: url.pathname,
        headers: req.headers,
        rawBody,
        clientIp: req.socket.remoteAddress || 'unknown'
      })
      return json(res, result.status, result.body)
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
  shuttingDown = true
  if (reconnectTimer) clearTimeout(reconnectTimer)
  reconnectTimer = null
  server.close()
  try { socket?.end(undefined) } catch {}
  try { await auth.close() } catch {}
}
process.on('SIGTERM', shutdown)
process.on('SIGINT', shutdown)
