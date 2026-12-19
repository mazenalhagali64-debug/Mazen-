import { assertEquals } from "https://deno.land/std@0.224.0/assert/mod.ts"
import { handleSendSms } from "./index.ts"

const secret = "v1,whsec_dGVzdC1zZWNyZXQ"

function configure() {
  Deno.env.set("SEND_SMS_HOOK_SECRET", secret)
  Deno.env.set("WA_OTP_ENABLED", "true")
}

Deno.test("send-sms rejects a request without a Standard Webhooks signature", async () => {
  configure()
  const response = await handleSendSms(new Request("https://local.test/send-sms", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ user: { phone: "+15555550123" }, sms: { otp: "123456" } }),
  }))
  assertEquals(response.status, 401)
})

Deno.test("send-sms rejects an invalid Standard Webhooks signature", async () => {
  configure()
  const response = await handleSendSms(new Request("https://local.test/send-sms", {
    method: "POST",
    headers: {
      "content-type": "application/json",
      "webhook-id": "msg_test_123",
      "webhook-timestamp": String(Math.floor(Date.now() / 1000)),
      "webhook-signature": "v1,ZmFrZS1zaWduYXR1cmU=",
    },
    body: JSON.stringify({ user: { phone: "+15555550123" }, sms: { otp: "123456" } }),
  }))
  assertEquals(response.status, 401)
})

Deno.test("send-sms rejects an expired Standard Webhooks timestamp", async () => {
  configure()
  const response = await handleSendSms(new Request("https://local.test/send-sms", {
    method: "POST",
    headers: {
      "content-type": "application/json",
      "webhook-id": "msg_test_old",
      "webhook-timestamp": "1",
      "webhook-signature": "v1,ZmFrZS1zaWduYXR1cmU=",
    },
    body: JSON.stringify({ user: { phone: "+15555550123" }, sms: { otp: "123456" } }),
  }))
  assertEquals(response.status, 401)
})
