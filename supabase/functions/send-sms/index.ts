import { Webhook } from "https://esm.sh/standardwebhooks@1.0.0"

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json", "Cache-Control": "no-store" },
  })

function required(name: string): string {
  const value = Deno.env.get(name)?.trim()
  if (!value) throw new Error("missing_configuration")
  return value
}

async function hmacHex(secret: string, value: string): Promise<string> {
  const key = await crypto.subtle.importKey(
    "raw",
    new TextEncoder().encode(secret),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"],
  )
  const signature = await crypto.subtle.sign("HMAC", key, new TextEncoder().encode(value))
  return Array.from(new Uint8Array(signature), byte => byte.toString(16).padStart(2, "0")).join("")
}

export async function handleSendSms(req: Request): Promise<Response> {
  if (req.method !== "POST") return json({ error: "method_not_allowed" }, 405)

  const secret = Deno.env.get("SEND_SMS_HOOK_SECRET")
  if (!secret || !secret.startsWith("v1,whsec_")) {
    return json({ error: "hook_not_configured" }, 503)
  }

  let event: { user?: { phone?: string }; sms?: { otp?: string } }
  try {
    const raw = await req.text()
    if (raw.length > 20_000) return json({ error: "payload_too_large" }, 413)
    event = new Webhook(secret.slice("v1,whsec_".length)).verify(
      raw,
      Object.fromEntries(req.headers),
    ) as typeof event
  } catch {
    return json({ error: "invalid_hook_signature" }, 401)
  }

  if (Deno.env.get("WA_OTP_ENABLED") !== "true") {
    return json({ error: "whatsapp_otp_not_enabled" }, 503)
  }

  const phone = event.user?.phone ?? ""
  const otp = event.sms?.otp ?? ""
  if (!/^\+[1-9]\d{7,14}$/.test(phone) || !/^\d{4,10}$/.test(otp)) {
    return json({ error: "invalid_auth_event" }, 400)
  }

  let gatewayUrl: URL
  let bearerSecret: string
  let hmacSecret: string
  try {
    gatewayUrl = new URL(required("WA_GATEWAY_URL"))
    bearerSecret = required("WA_GATEWAY_BEARER_SECRET")
    hmacSecret = required("WA_GATEWAY_HMAC_SECRET")
    if (gatewayUrl.protocol !== "https:" || gatewayUrl.username || gatewayUrl.password ||
        gatewayUrl.search || gatewayUrl.hash || !gatewayUrl.hostname ||
        new TextEncoder().encode(bearerSecret).length < 32 ||
        new TextEncoder().encode(hmacSecret).length < 32) {
      throw new Error("invalid_gateway_configuration")
    }
  } catch {
    return json({ error: "whatsapp_gateway_not_configured" }, 503)
  }

  const path = "/v1/messages/otp"
  const timestamp = String(Math.floor(Date.now() / 1000))
  const nonce = crypto.randomUUID().replaceAll("-", "")
  const rawBody = JSON.stringify({
    phoneE164: phone,
    otp,
    requestId: crypto.randomUUID(),
  })
  const signature = await hmacHex(
    hmacSecret,
    `POST\n${path}\n${timestamp}\n${nonce}\n${rawBody}`,
  )

  try {
    const response = await fetch(new URL(path, gatewayUrl), {
      method: "POST",
      headers: {
        Authorization: `Bearer ${bearerSecret}`,
        "Content-Type": "application/json",
        "X-Mataemna-Timestamp": timestamp,
        "X-Mataemna-Nonce": nonce,
        "X-Mataemna-Signature": signature,
      },
      body: rawBody,
      signal: AbortSignal.timeout(3_500),
    })
    if (!response.ok) return json({ error: "whatsapp_delivery_failed" }, 502)
    return json({})
  } catch {
    return json({ error: "whatsapp_gateway_unreachable" }, 502)
  }
}

if (import.meta.main) Deno.serve(handleSendSms)
