# Mataemna WhatsApp Gateway

This service is intentionally isolated from the admin app and Supabase Edge Functions.

## Current status

Architecture scaffold only. No WhatsApp account has been linked, no QR has been generated, and no message has been sent. Do not mark the integration as connected until a real device link and end-to-end OTP test succeed.

## Responsibilities

- Own the WhatsApp transport connection and reconnect lifecycle.
- Keep the WhatsApp session only in encrypted persistent storage mounted at runtime.
- Never commit session files, QR payloads, access tokens, or phone numbers to Git.
- Expose an authenticated internal API to the admin backend; never expose the WhatsApp transport directly to customer apps.
- Return only connection state and a short-lived QR challenge to an authorized admin.
- Send one-time verification codes only after rate limits and abuse checks pass.
- Store only a keyed hash of each OTP; expire codes quickly and cap attempts/resends.
- Redact QR values, OTPs, auth headers, and session data from logs.

## API contract (planned)

- `GET /health`: liveness only; no secrets or connection details.
- `GET /v1/status`: authenticated admin-only connection state.
- `POST /v1/pairing/start`: authenticated admin-only; returns a short-lived QR challenge.
- `POST /v1/pairing/logout`: authenticated admin-only; logs out and clears the encrypted session.
- `POST /internal/otp/send`: service-to-service only; accepts normalized phone and a server-generated OTP request ID. It must not accept an OTP chosen by a client.
- `POST /internal/otp/verify`: service-to-service only; validates the submitted code against its hash, expiry, attempt count, and request ID.

## Security requirements

1. Bind every pairing and status operation to the platform admin role.
2. Use a separate service secret between Supabase and this gateway; store it only in deployment secrets.
3. Encrypt session data at rest with a key stored outside the repository and outside the session volume.
4. Persist session data on a durable private volume; ephemeral filesystems are not acceptable.
5. Apply per-phone, per-device, and global rate limits; add a platform emergency stop.
6. Do not send marketing or bulk messages. Verification messages must be user-initiated and limited.
7. Do not treat QR pairing as proof that a customer's phone number is verified. Verification requires a fresh OTP challenge delivered to that number and successfully entered in the customer app.
8. Keep the WhatsApp gateway private where possible; use HTTPS and strict origin/authentication checks.

## Deployment gate

Do not deploy the QR transport on a free host unless its current terms provide:
- a continuously running process suitable for the connection,
- durable private storage across restarts/redeploys,
- secure secret management,
- enough memory and connection capacity.

A sleeping service or ephemeral filesystem is a hard blocker because it can disconnect the WhatsApp account or lose its session. GitHub Actions and Supabase Edge Functions are not substitutes for this long-running connection.

## Provider decision

The preferred production route is the official WhatsApp Business Platform API where its onboarding, policy, and pricing are acceptable. A WhatsApp Web/Linked Devices automation library is unofficial and can trigger account restrictions; this scaffold does not silently enable one. Any such provider must be reviewed and explicitly selected before implementation.
