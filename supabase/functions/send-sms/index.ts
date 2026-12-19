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

Deno.serve(async (req: Request) => {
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

  // This integration stays disabled until an approved Meta sender, template,
  // opt-in flow and secrets are configured by the project owner.
  if (Deno.env.get("WA_OTP_ENABLED") !== "true") {
    return json({ error: "whatsapp_otp_not_enabled" }, 503)
  }

  const phone = event.user?.phone ?? ""
  const otp = event.sms?.otp ?? ""
  if (!/^\+[1-9]\d{7,14}$/.test(phone) || !/^\d{4,10}$/.test(otp)) {
    return json({ error: "invalid_auth_event" }, 400)
  }

  let token: string
  let phoneNumberId: string
  let templateName: string
  let language: string
  let version: string
  try {
    token = required("META_WHATSAPP_ACCESS_TOKEN")
    phoneNumberId = required("META_WHATSAPP_PHONE_NUMBER_ID")
    templateName = required("META_WHATSAPP_AUTH_TEMPLATE")
    language = Deno.env.get("META_WHATSAPP_TEMPLATE_LANGUAGE")?.trim() || "en"
    version = Deno.env.get("META_GRAPH_API_VERSION")?.trim() || "v27.0"
    if (!/^\d+$/.test(phoneNumberId) || !/^[a-z0-9_]{3,128}$/.test(templateName) ||
        !/^[a-z]{2,3}(?:_[A-Z]{2})?$/.test(language) || !/^v\d+\.0$/.test(version)) {
      throw new Error("invalid_configuration")
    }
  } catch {
    return json({ error: "whatsapp_provider_not_configured" }, 503)
  }

  const endpoint = `https://graph.facebook.com/${version}/${phoneNumberId}/messages`
  try {
    const response = await fetch(endpoint, {
      method: "POST",
      headers: {
        Authorization: `Bearer ${token}`,
        "Content-Type": "application/json",
      },
      signal: AbortSignal.timeout(4_500),
      body: JSON.stringify({
        messaging_product: "whatsapp",
        recipient_type: "individual",
        to: phone.slice(1),
        type: "template",
        template: {
          name: templateName,
          language: { code: language },
          components: [
            { type: "body", parameters: [{ type: "text", text: otp }] },
            {
              type: "button",
              sub_type: "url",
              index: "0",
              parameters: [{ type: "text", text: otp }],
            },
          ],
        },
      }),
    })
    if (!response.ok) {
      // Never log provider payloads: they may contain phone numbers or message data.
      return json({ error: "whatsapp_delivery_failed" }, 502)
    }
    return json({})
  } catch {
    return json({ error: "whatsapp_provider_unreachable" }, 502)
  }
})
