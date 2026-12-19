# Mataemna OTP delivery decision

Status: Supabase Auth Send SMS hook is deployed to the connected project as `send-sms` (version 1). The official Meta WhatsApp Cloud API adapter is implemented and deployed, but deliberately disabled. No Meta Business sender, approved authentication template, webhook secret, or provider credentials are configured; no live OTP has been sent.

## Country-aware routing

- Syrian mobile numbers (+963): send OTP by SMS through a provider that confirms live transactional delivery to the destination operator. Do not route +963 through WhatsApp Business Platform; current platform country restrictions exclude Syria.
- Other eligible countries: WhatsApp OTP may be preferred only after confirming the business account, sender, and recipient country are eligible. Use SMS fallback only where the SMS route is confirmed.
- Never mark a phone number verified until Supabase Auth successfully verifies the OTP.
- Do not claim a 98% cost reduction for Syrian numbers: the WhatsApp Business route is not available for +963, so Syrian OTP remains SMS-costed unless a different permitted channel is independently validated.

## Supabase integration (implemented; activation blocked on provider setup)

Use Supabase Auth phone OTP and its Send SMS Auth Hook. The Edge Function is deployed at:

`https://ohyhkbyiqlknvhdgetpd.supabase.co/functions/v1/send-sms`

It verifies the Standard Webhooks signature, validates E.164 and numeric OTP input, sends only an approved authentication template through Meta's official WhatsApp Cloud API, times out provider calls, and never logs OTPs or provider response bodies. It is fail-closed: `WA_OTP_ENABLED` must explicitly equal `true`.

Required Supabase Edge Function secrets (set only in Supabase secret management):
- `SEND_SMS_HOOK_SECRET` — the exact Standard Webhooks secret generated when configuring the Auth Hook.
- `WA_OTP_ENABLED=false` initially; change to `true` only after all Meta checks pass.
- `META_WHATSAPP_ACCESS_TOKEN`
- `META_WHATSAPP_PHONE_NUMBER_ID`
- `META_WHATSAPP_AUTH_TEMPLATE` — an approved AUTHENTICATION template with a COPY_CODE OTP button.
- Optional: `META_WHATSAPP_TEMPLATE_LANGUAGE` (default `en`), `META_GRAPH_API_VERSION` (default `v27.0`).

Configure Authentication > Hooks > Send SMS as an HTTP Hook pointing to the URL above. The hook must use its generated Standard Webhooks secret and the function's JWT verification remains disabled because signature verification is performed inside the function. Enable Supabase Phone provider, keep automatic SMS confirmation disabled, and use Supabase Auth's normal `signInWithOtp` / `verifyOtp` client flow. Never implement a client-generated OTP.

The connected Supabase project is active and the Edge Function is deployed, but this chat integration cannot set Supabase Edge Function secrets or complete Meta Business onboarding/template approval. Do not enable the hook or `WA_OTP_ENABLED` until those are configured.

Official guide: https://supabase.com/docs/guides/auth/auth-hooks/send-sms-hook

## Syria provider evaluation (18 Dec 2026)

### Candidate A — MsgPlus (Syriatel-focused pilot)
Public provider material describes an OTP-only service connected to Syriatel BMS, with local-currency packages and sandbox testing. This is a vendor claim, not independently tested delivery. The material reviewed does not establish MTN support.
- https://sms.msgplus.tech/en/about-msgplus
- Before adoption: confirm legal business onboarding, sandbox access, API documentation, sender/template approval, price, refunds, and whether MTN is supported.

### Candidate B — Messaggio (both networks listed; expensive published rates)
Its Syria page lists MTN at EUR 0.36667/SMS and Syriatel at EUR 0.47000/SMS, while noting that pricing is flexible and should be confirmed with its manager. Treat these as indicative published rates, not a binding quote.
- https://messaggio.com/bulk-sms/syria/

### Candidate C — Infobip (not suitable for self-serve Syria trial)
Infobip's self-sign-up SMS trial explicitly excludes Syria. Its documentation says unsupported-country traffic requires contacting support; do not assume trial credits can be used for +963.
- https://www.infobip.com/docs/sms/get-started

### Not selected
Do not select Vonage or Telnyx solely from generic country SMS documentation. Confirm their account-specific A2P OTP route, current coverage, sender registration, and carrier reach before any implementation.

## Required safeguards

- Normalize and validate phone numbers to E.164 using the current national numbering plan; do not hard-code obsolete prefixes.
- Rate-limit OTP requests per phone, IP/device, and account.
- Enforce OTP expiry and attempt limits in Supabase Auth.
- Add CAPTCHA/abuse protection before production.
- Log provider outcome metadata only; never log OTP values or credentials.
- Do not silently downgrade to an insecure client-generated or fixed code.
- If no provider is configured or a send fails, return a clear retry/fallback error and do not create a verified session.

## Activation checklist

1. Obtain a provider account and written confirmation of delivery to the intended Syrian operators.
2. Store API credentials as Supabase Edge Function secrets; never put them in the Android app or GitHub.
3. Deploy a server-side provider adapter and configure Supabase Auth > Hooks > Send SMS.
4. Configure phone OTP in Supabase Auth and test real delivery on real SIM cards for each supported operator.
5. Test wrong codes, expired codes, repeated requests, rate limits, provider outage, and account recovery.
6. Only then enable phone verification in customer app production builds.

## Current blocker

Meta Business Platform requires a registered sender, a permanent access token, a phone-number ID, and an approved AUTHENTICATION template. These are not the personal WhatsApp linked-device QR credentials. A personal WhatsApp QR session is unofficial, can be restricted, and is not an acceptable production OTP transport. The currently deployed adapter remains disabled until the Meta business setup and Supabase secrets are configured.

The Edge Function deployment is not proof of message delivery. No fake OTP, fixed production code, or unverified account state will be used.
