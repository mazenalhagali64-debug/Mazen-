import test from 'node:test'
import assert from 'node:assert/strict'
import { createHmac, randomBytes } from 'node:crypto'
import { createOtpDelivery } from '../src/otp-delivery.mjs'
import { createFakeWhatsAppProvider } from './fake-whatsapp-provider.mjs'

const bearerSecret = 'test-bearer-secret-0123456789-abcdefghijk'
const hmacSecret = 'test-hmac-secret-0123456789-abcdefghijk'
const phoneE164 = '+4915112345678'

function harness({ time = 1_800_000_000_000, limit = 3, nonceStore = new Map() } = {}) {
  let now = time
  const sent = []
  const provider = createFakeWhatsAppProvider(sent)
  const deliver = createOtpDelivery({ provider, bearerSecret, hmacSecret, now: () => now, nonceStore })
  function request({ nonce = randomBytes(18).toString('base64url'), phone = phoneE164, otp = '123456', ip = '192.0.2.10', at = now, signatureOverride, bearer = bearerSecret, omitSignature = false } = {}) {
    const timestamp = String(at)
    const rawBody = JSON.stringify({ phoneE164: phone, otp, requestId: 'ci-request-0001' })
    const signature = createHmac('sha256', hmacSecret)
      .update(`POST\n/v1/messages/otp\n${timestamp}\n${nonce}\n${rawBody}`).digest('hex')
    return deliver({
      method: 'POST',
      path: '/v1/messages/otp',
      headers: {
        authorization: `Bearer ${bearer}`,
        'x-mataemna-timestamp': timestamp,
        'x-mataemna-nonce': nonce,
        ...(omitSignature ? {} : { 'x-mataemna-signature': signatureOverride ?? signature })
      },
      rawBody,
      clientIp: ip
    })
  }
  return { request, sent, advance(ms) { now += ms }, setNow(v) { now = v } }
}

test('accepts a signed request and calls the fake provider contract without returning the OTP', async () => {
  const h = harness()
  const result = await h.request()
  assert.equal(result.status, 200)
  assert.deepEqual(result.body, {})
  assert.equal(h.sent.length, 1)
  assert.equal(h.sent[0].phoneE164, phoneE164)
  assert.equal(h.sent[0].code, '123456')
})

test('rejects a replayed nonce', async () => {
  const h = harness()
  const nonce = 'fixed-replay-nonce-0001'
  assert.equal((await h.request({ nonce })).status, 200)
  assert.equal((await h.request({ nonce })).status, 409)
  assert.equal(h.sent.length, 1)
})

test('rejects an invalid HMAC signature and stale timestamp', async () => {
  const h = harness()
  assert.equal((await h.request({ signatureOverride: '0'.repeat(64) })).status, 401)
  assert.equal((await h.request({ at: 1_799_999_800_000 })).status, 401)
  assert.equal(h.sent.length, 0)
})


test('rejects a missing signature header', async () => {
  const h = harness()
  assert.equal((await h.request({ omitSignature: true })).status, 401)
  assert.equal(h.sent.length, 0)
})

test('rejects an incorrect Bearer secret', async () => {
  const h = harness()
  assert.equal((await h.request({ bearer: 'wrong-bearer-secret-0123456789-abcdefghijk' })).status, 401)
  assert.equal(h.sent.length, 0)
})

test('rejects a stale timestamp before nonce consumption', async () => {
  const h = harness()
  assert.equal((await h.request({ at: 1_799_999_800_000 })).status, 401)
  assert.equal(h.sent.length, 0)
})


test('uses a shared atomic nonce store across gateway instances', async () => {
  const consumed = new Set()
  const nonceStore = {
    async consume(nonce) {
      if (consumed.has(nonce)) return false
      consumed.add(nonce)
      return true
    }
  }
  const first = harness({ nonceStore })
  const second = harness({ nonceStore })
  const nonce = 'shared-store-nonce-00001'
  assert.equal((await first.request({ nonce })).status, 200)
  assert.equal((await second.request({ nonce })).status, 409)
})

test('fails closed when the shared nonce store is unavailable', async () => {
  const h = harness({ nonceStore: { async consume() { throw new Error('offline') } } })
  assert.equal((await h.request()).status, 503)
  assert.equal(h.sent.length, 0)
})

test('rejects invalid phone and OTP payloads', async () => {
  const h = harness()
  assert.equal((await h.request({ phone: '0912345678' })).status, 400)
  assert.equal((await h.request({ otp: 'not-a-code' })).status, 400)
  assert.equal(h.sent.length, 0)
})

test('limits OTP delivery to three requests per phone per hour', async () => {
  const h = harness()
  assert.equal((await h.request()).status, 200)
  h.advance(60_001)
  assert.equal((await h.request()).status, 200)
  h.advance(60_001)
  assert.equal((await h.request()).status, 200)
  h.advance(60_001)
  assert.equal((await h.request()).status, 429)
  assert.equal(h.sent.length, 3)
})

test('limits requests per source IP independently', async () => {
  const h = harness()
  for (let i = 0; i < 20; i++) {
    const result = await h.request({ phone: `+491511234${String(i).padStart(4, '0')}` })
    assert.equal(result.status, 200)
  }
  const blocked = await h.request({ phone: '+447700900123' })
  assert.equal(blocked.status, 429)
})

test('consumes nonces atomically under concurrent replay attempts', async () => {
  const h = harness()
  const nonce = 'concurrent-replay-nonce-01'
  const results = await Promise.all([h.request({ nonce }), h.request({ nonce })])
  assert.deepEqual(results.map(x => x.status).sort(), [200, 409])
  assert.equal(h.sent.length, 1)
})
