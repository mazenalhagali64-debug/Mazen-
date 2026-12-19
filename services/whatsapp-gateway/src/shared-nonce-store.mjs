const SUPABASE_URL = process.env.SUPABASE_URL || ''
const SUPABASE_SERVICE_ROLE_KEY = process.env.SUPABASE_SERVICE_ROLE_KEY || ''

export function createSharedNonceStore({ fetchImpl = fetch } = {}) {
  if (!/^https:\/\//.test(SUPABASE_URL) || Buffer.byteLength(SUPABASE_SERVICE_ROLE_KEY) < 32) {
    throw new Error('shared_nonce_store_not_configured')
  }
  return {
    async consume(nonce, expiresAt) {
      const response = await fetchImpl(new URL('/rest/v1/rpc/consume_gateway_nonce', SUPABASE_URL), {
        method: 'POST',
        headers: {
          apikey: SUPABASE_SERVICE_ROLE_KEY,
          authorization: `Bearer ${SUPABASE_SERVICE_ROLE_KEY}`,
          'content-type': 'application/json',
          'cache-control': 'no-store'
        },
        body: JSON.stringify({ p_nonce: nonce, p_expires_at: new Date(expiresAt).toISOString() }),
        signal: AbortSignal.timeout(2500)
      })
      if (!response.ok) throw new Error('shared_nonce_store_unavailable')
      return response.json()
    }
  }
}
