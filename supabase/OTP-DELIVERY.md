# Mataemna OTP delivery

Status: implementation in PR-B only. No production migration, Supabase deployment, gateway deployment, or real WhatsApp pairing is performed by CI.

## Decision: keep Supabase Auth OTP

Use the Supabase Auth Send SMS HTTP Hook as the delivery adapter. Supabase Auth remains responsible for generating, expiring, and verifying OTPs:

- Client keeps `signInWithOtp({ phone, options: { shouldCreateUser: true, captchaToken } })`.
- Supabase Auth creates the OTP and includes it in the signed Send SMS Hook payload.
- `supabase/functions/send-sms` verifies the Standard Webhooks signature, then forwards the OTP to the gateway.
- Client keeps `verifyOtp({ phone, token, type: 'sms' })`.

No client-generated code, custom OTP table, or custom verification endpoint is introduced. The Send SMS Hook is specifically intended to replace message delivery and supports alternate delivery channels; it does not replace Supabase Auth's OTP verification.

## Gateway request security

The Edge Function sends `POST /v1/messages/otp` with:

- A dedicated Bearer secret.
- HMAC-SHA256 over `method\npath\ntimestamp\nnonce\nraw-body`.
- A Unix timestamp accepted only within 60 seconds.
- A cryptographically random nonce consumed once.
- A small JSON body containing E.164 phone, Supabase-generated OTP, and request ID.

The gateway rejects invalid signatures, stale timestamps, replayed nonces, malformed numbers/codes, and rate-limited requests. Current per-process limits are 3 OTP deliveries per phone per hour and 20 per source IP per hour. OTP values and secrets are never written to application logs or returned to clients. The short-lived QR image is returned only to the authenticated admin UI through `admin-api` for pairing; it is not written to logs.

Replay protection uses the shared atomic `private.gateway_nonces` table through the `consume_gateway_nonce` RPC. Per-phone and ingress-IP delivery counters are still process-local, so keep one active gateway instance until shared atomic rate-limit storage and instance fencing are implemented and tested. The gateway sees the Auth Hook's ingress address, which may be a shared Supabase egress IP rather than the customer's IP; Supabase Auth's own per-client-IP limit is the actual customer-IP control. The gateway's 20/hour ingress cap is deliberately conservative and must be aligned with the project's total Auth SMS quota before real use.

## WhatsApp transport caveat

The gateway's current provider adapter uses the existing Baileys linked-device session. This is not the official WhatsApp Business Platform API. It is an unofficial integration and may be restricted by WhatsApp; do not connect a real personal number until the owner explicitly approves the risk. CI uses a fake provider only and never pairs a real number.

The Meta WhatsApp Business Cloud API is a different transport and requires a registered business sender and approved authentication template. It is not used by this PR's gateway route.

## Required secrets (manual setup; never place them in Git or chat)

Supabase Edge Function secrets:
- `WHATSAPP_GATEWAY_URL`: HTTPS base URL used by the admin-only pairing proxy in `admin-api`.
- `WHATSAPP_GATEWAY_TOKEN`: the gateway's `GATEWAY_ADMIN_TOKEN`, used only server-side by `admin-api` for status and QR pairing.
- `SEND_SMS_HOOK_SECRET`: exact Standard Webhooks secret generated for the Auth Hook.
- `WA_OTP_ENABLED=false` initially; enable only after manual review and a successful approved test.
- `WA_GATEWAY_URL`: HTTPS base URL of the gateway.
- `WA_GATEWAY_BEARER_SECRET`: random secret, at least 32 bytes.
- `WA_GATEWAY_HMAC_SECRET`: a separate random secret, at least 32 bytes.

Gateway host secrets:
- `GATEWAY_ADMIN_TOKEN`
- `SESSION_ENCRYPTION_KEY`: 32 bytes encoded as 64 hex characters.
- `GATEWAY_OTP_BEARER_SECRET`: same value as `WA_GATEWAY_BEARER_SECRET`.
- `GATEWAY_OTP_HMAC_SECRET`: same value as `WA_GATEWAY_HMAC_SECRET`.
- `SUPABASE_URL`: server-side Supabase project URL used only for the nonce RPC.
- `SUPABASE_SERVICE_ROLE_KEY`: server-side service-role key used only by the gateway nonce store; never expose it to clients.

Do not add these values to GitHub Actions for the fake-provider CI. If a separate test Supabase project is later needed, ask the owner to create it and add only its test secrets to GitHub Actions Secrets. No test project is created by this PR.

## Manual Supabase Auth configuration checklist

1. Enable the Phone provider in Authentication > Sign In / Providers.
2. Keep automatic phone confirmation disabled; otherwise Auth may skip OTP delivery and the hook will not run.
3. Deploy the `send-sms` Edge Function with JWT verification disabled for this webhook endpoint (`verify_jwt=false`); its Standard Webhooks signature is the request authentication. Then configure Authentication > Hooks > Send SMS as an HTTP Hook pointing to that function.
4. Use the Standard Webhooks secret generated for that hook as `SEND_SMS_HOOK_SECRET`.
5. Configure CAPTCHA under Authentication > Bot and Abuse Protection. Choose Cloudflare Turnstile or hCaptcha, save the provider secret in Supabase, and ensure the client obtains a fresh challenge token and passes it as `captchaToken` to `signInWithOtp`.
6. Confirm the configured Auth limits in Authentication > Rate Limits. Supabase's hosted Auth documentation currently lists 360 OTP sends per hour per project, a 60-second minimum interval before another OTP can be sent, and 360 verification requests per hour per IP (with bursts up to 30). These are configurable. The 3-per-phone/hour gateway limit is an additional stricter safeguard. The gateway sees the Auth Hook's ingress address, which may be shared egress; Supabase Auth's own verification IP limit is the customer-IP control. There is no separate per-code attempt counter configured by this PR; failed verification attempts are constrained by Auth's IP rate limit. See [Supabase Auth rate limits](https://supabase.com/docs/guides/deployment/going-into-prod#auth-rate-limits).
7. Do not set `WA_OTP_ENABLED=true` until the gateway is deployed with both OTP secrets, its TLS endpoint is reachable, and the owner approves using the linked-device transport.

The repository code calls `getCaptcha()`, but this PR's CI cannot prove that the hosted project's CAPTCHA provider, site key, secret key, or dashboard toggle is configured correctly. Those settings must be verified manually in the Supabase Dashboard.

## Verified-phone checkout rule

Migration `0008_require_verified_customer_phone.sql` derives the order phone from `auth.users.phone` only when `phone_confirmed_at` is non-null. The legacy `p_phone` RPC parameter is retained for compatibility but ignored. A unique partial index on `profiles.phone` prevents duplicate profile numbers.

This migration is included for local CI only. Never apply it to production from this PR. It may fail on an existing database if duplicate profile phone values already exist; inspect and resolve duplicates before any future production rollout.

## CI test scope

CI uses a new local Supabase database and a fake WhatsApp provider. The current checks cover:

- Supabase Auth OTP request and successful verification using local fixed test numbers.
- Phone binding (a fixed code configured for one number is rejected for another number).
- Auth verification rate limiting.
- pgTAP coverage for verified-phone checkout, role-based RLS, and restaurant-offer visibility and cashier/admin boundaries.
- Gateway signature, timestamp, nonce replay, fake-provider delivery, and delivery rate-limit tests.

Important limitation: Supabase's fixed `auth.sms.test_otp` codes are intentionally reusable and do not expire. Therefore this local CI path does not prove single-use OTP behavior, dynamic-code expiry, or concurrent single-use verification. Those semantics are handled by Supabase Auth for real generated OTPs, but require a dynamic test SMS hook/provider to verify end-to-end. CI uses no production credentials and never pairs a real WhatsApp number.
