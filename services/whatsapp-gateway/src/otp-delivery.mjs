import { createHmac, timingSafeEqual } from 'node:crypto'
import { safeTokenMatch } from './security.mjs'

const OTP_PATH = '/v1/messages/otp'
const WINDOW_MS = 60_000
const PHONE_HOUR_LIMIT = 3
const IP_HOUR_LIMIT = 20

function digest(secret, value) {
  return createHmac('sha256', secret).update(value).digest()
}

function equalHex(expected, actual) {
  if (typeof actual !== 'string' || !/^[a-f0-9]{64}$/i.test(actual)) return false
  const supplied = Buffer.from(actual, 'hex')
  return supplied.length === expected.length && timingSafeEqual(expected, supplied)
}

export function createOtpDelivery({ provider, bearerSecret, hmacSecret, now = () => Date.now(), nonceStore = new Map(), phoneEvents = new Map(), ipEvents = new Map() }) {
  if (!provider || typeof provider.sendVerificationMessage !== 'function') throw new Error('invalid_provider_contract')
  if (Buffer.byteLength(bearerSecret || '') < 32 || Buffer.byteLength(hmacSecret || '') < 32) throw new Error('otp_gateway_secrets_too_short')

  return async function deliver({ method, path, headers, rawBody, clientIp }) {
    if (method !== 'POST' || path !== OTP_PATH) return { status: 404, body: { error: 'not_found' } }
    if (!safeTokenMatch(headers.authorization, bearerSecret)) return { status: 401, body: { error: 'unauthorized' } }

    const timestamp = headers['x-mataemna-timestamp']
    const nonce = headers['x-mataemna-nonce']
    const signature = headers['x-mataemna-signature']
    if (!/^\d{10,13}$/.test(timestamp || '') || !/^[A-Za-z0-9_-]{16,128}$/.test(nonce || '')) {
      return { status: 401, body: { error: 'invalid_signature_headers' } }
    }
    const timestampMs = Number(timestamp) * (String(timestamp).length === 10 ? 1000 : 1)
    if (!Number.isSafeInteger(timestampMs) || Math.abs(now() - timestampMs) > WINDOW_MS) {
      return { status: 401, body: { error: 'stale_request' } }
    }

    const expected = digest(hmacSecret, `${method}\n${path}\n${timestamp}\n${nonce}\n${rawBody}`)
    if (!equalHex(expected, signature)) return { status: 401, body: { error: 'invalid_signature' } }

    let nonceAccepted = false
    try {
      if (typeof nonceStore?.consume === 'function') {
        nonceAccepted = await nonceStore.consume(nonce, now() + WINDOW_MS)
      } else {
        for (const [key, expiresAt] of nonceStore) if (expiresAt <= now()) nonceStore.delete(key)
        nonceAccepted = !nonceStore.has(nonce)
        if (nonceAccepted) nonceStore.set(nonce, now() + WINDOW_MS)
      }
    } catch {
      return { status: 503, body: { error: 'replay_protection_unavailable' } }
    }
    if (!nonceAccepted) return { status: 409, body: { error: 'replayed_request' } }

    let payload
    try { payload = JSON.parse(rawBody) } catch { return { status: 400, body: { error: 'invalid_json' } } }
    const phoneE164 = payload?.phoneE164
    const code = payload?.otp
    const requestId = payload?.requestId
    if (!/^\+[1-9]\d{7,14}$/.test(phoneE164 || '') || !/^\d{4,10}$/.test(code || '') ||
        typeof requestId !== 'string' || requestId.length < 8 || requestId.length > 128) {
      return { status: 400, body: { error: 'invalid_auth_event' } }
    }

    const ip = typeof clientIp === 'string' && clientIp.length <= 128 ? clientIp : 'unknown'
    const phoneLimit = checkLimit(phoneEvents, phoneE164, now(), PHONE_HOUR_LIMIT, 60 * 60_000)
    if (!phoneLimit) return { status: 429, body: { error: 'phone_rate_limited' } }
    const ipLimit = checkLimit(ipEvents, ip, now(), IP_HOUR_LIMIT, 60 * 60_000)
    if (!ipLimit) return { status: 429, body: { error: 'ip_rate_limited' } }

    try {
      await provider.sendVerificationMessage({ phoneE164, code, requestId })
      return { status: 200, body: {} }
    } catch {
      return { status: 502, body: { error: 'delivery_failed' } }
    }
  }
}

function checkLimit(store, key, time, max, period) {
  const events = (store.get(key) || []).filter(t => t > time - period)
  if (events.length >= max) {
    store.set(key, events)
    return false
  }
  events.push(time)
  store.set(key, events)
  return true
}
