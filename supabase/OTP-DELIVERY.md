# Mataemna OTP delivery decision

Status: architecture decision only. No provider is connected and no live OTP delivery is enabled.

## Country-aware routing

- Syrian mobile numbers (+963): use an SMS provider that explicitly supports Syria. Do not attempt WhatsApp Business API for these recipients; WhatsApp Business Platform country restrictions block +963 recipients.
- Other eligible countries: prefer WhatsApp OTP only when the selected provider confirms both the business sender and destination are eligible. If WhatsApp delivery fails, fall back to SMS only when that destination is supported.
- Never mark a phone number verified until Supabase Auth successfully verifies the OTP.
- Never expose provider API keys or Supabase service-role credentials in Android apps, GitHub source, or client-visible configuration.

## Supabase integration

Use Supabase Auth phone OTP and its Send SMS Auth Hook as the server-side delivery integration point. The hook can route to a regional SMS provider or alternate messaging channel and can implement provider fallback. Keep provider adapters server-side in Supabase Edge Functions.

## Syria SMS provider candidates to evaluate

These providers publicly advertise Syria (+963) SMS coverage; this is not a statement that an account, route, sender ID, price, or delivery has been verified:

- Messaggio: https://messaggio.com/sms-gateway-api/syria/
- Vonage Syria SMS guidelines: https://api.support.vonage.com/hc/en-us/articles/204017933-Syria-SMS-Features-and-Restrictions
- Telnyx Syria SMS guidelines: https://support-v2.telnyx.com/en/articles/6680256-syria-sms-guidelines

Before choosing one, obtain written confirmation of transactional OTP delivery to both Syriatel and MTN, sender-ID requirements, per-segment pricing, account funding/payment methods, delivery receipts, and any legal/business registration requirements.

## Required safeguards

- Normalize and validate phone numbers to E.164.
- Rate-limit OTP requests per phone, IP/device, and account.
- Enforce OTP expiry and attempt limits in Supabase Auth.
- Add CAPTCHA/abuse protection before production.
- Log provider outcome metadata only; never log OTP values or credentials.
- Do not silently downgrade to an insecure client-generated or fixed code.
- If no provider is configured or a send fails, return a clear retry/fallback error and do not create a verified session.

## Activation checklist

1. Select and verify a Syria-capable SMS provider and account.
2. Store its API credentials as Supabase Edge Function secrets.
3. Deploy the server-side provider adapter and configure Supabase Auth > Hooks > Send SMS.
4. Configure phone OTP in Supabase Auth and test real delivery on Syriatel and MTN.
5. Test wrong codes, expired codes, repeated requests, rate limits, provider outage, and account recovery.
6. Only then enable phone verification in customer app production builds.
