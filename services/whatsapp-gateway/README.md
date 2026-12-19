# Mataemna WhatsApp Gateway

This service is intentionally isolated from the admin app and Supabase Edge Functions.

## Current status

Gateway foundation and encrypted session storage are implemented in the repository. No WhatsApp account has been linked, no QR has been generated, and no message has been sent. Do not mark the integration as connected until a real device link and end-to-end OTP test succeed.

The Supabase `admin-api` Edge Function is deployed (active version 3) and includes admin-only proxy actions for gateway status, pairing start, and QR retrieval. The separate `send-sms` Auth Hook adapter is deployed (active version 1) but remains fail-closed and inactive until its Auth Hook, webhook secret, Meta Business sender, approved authentication template, and provider credentials are configured.

The candidate Enzonic free server is not deployable in its current state: it returned HTTP 502 because the expected `src/server.mjs` application files were absent. Its free plan has not been shown to provide the durable private volume and at-rest encryption required for WhatsApp session storage. The Git repository setting was verified empty afterward; no repository-wide clone or reinstall was performed. Do not connect a WhatsApp account to this host.

## Responsibilities

- Own the WhatsApp transport connection and bounded reconnect lifecycle for transient disconnects.
- Keep the WhatsApp session only in encrypted persistent storage mounted at runtime.
- Never commit session files, QR payloads, access tokens, or phone numbers to Git.
- Expose an authenticated internal API to the admin backend; never expose the WhatsApp transport directly to customer apps.
- Return only connection state and a short-lived QR challenge to an authorized admin.
- Send one-time verification codes only after rate limits and abuse checks pass.
- Store only a keyed hash of each OTP; expire codes quickly and cap attempts/resends.
- Redact QR values, OTPs, auth headers, and session data from logs.

## API contract (implemented foundation)

- `GET /health`: liveness only; no secrets or connection details.
- `GET /v1/status`: authenticated status; never returns session data.
- `POST /v1/pairing/start`: authenticated; starts the WhatsApp connection and observes a 15-second cooldown.
- `GET /v1/pairing/qr`: authenticated; returns a QR image only while its 60-second in-memory challenge is valid.

Transient transport disconnects now trigger bounded exponential reconnect attempts (capped at 30 seconds); a logged-out session is not automatically re-paired. There is deliberately **no OTP send endpoint** in this experimental QR gateway. The customer app must use a server-side verified OTP flow; adding a message-sending endpoint before server-side challenge creation, durable rate limits, and verification storage would permit abuse.

The runtime pins Baileys 7.2.4 and uses an application-managed encrypted auth store. Credentials and all Signal key categories are serialized with Baileys BufferJSON and encrypted as one AES-256-GCM authenticated file. The 32-byte key is supplied through SESSION_ENCRYPTION_KEY and must be stored only in the host secret manager, separately from the data volume. The session directory must still be a durable private volume: encryption does not prevent session loss if the host deletes ephemeral storage. A wrong key or tampered file causes startup to fail closed rather than overwrite the session.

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

Do not deploy the QR transport on a host unless its current terms provide:
- a continuously running process suitable for the connection,
- durable private storage across restarts/redeploys,
- secure secret management,
- enough memory and connection capacity.

A sleeping service or ephemeral filesystem is a hard blocker because it can disconnect the WhatsApp account or lose its session. GitHub Actions and Supabase Edge Functions are not substitutes for this long-running connection.

## Selected experimental transport

For the requested Linked Devices QR experiment, the candidate transport is `@whiskeysockets/baileys`. It is unofficial, is not affiliated with WhatsApp, and may stop working or cause account restrictions. This is an opt-in experiment for the single dedicated test number only; it is not approved for production or bulk messaging.

The current Baileys documentation requires Node.js 20+ and explicitly warns that its `useMultiFileAuthState` helper is not recommended for production. Therefore this gateway does not use that helper. The custom encrypted auth store is implemented in this branch; it uses durable atomic file replacement and a key held only in deployment secrets. A durable private volume is still required before opening a real QR session.

References:
- https://baileys.wiki/quickstart
- https://baileys.wiki/authentication/session-management

## Implementation gates

1. [Implemented] AES-256-GCM encrypted auth-state file with atomic replacement, BufferJSON serialization, and tests for restart recovery, ciphertext-at-rest, and wrong-key failure.
2. [Implemented] Authenticated QR/status API with strict admin authorization and short QR expiry.
3. [Not implemented] QR transport OTP delivery. Do not add it until the customer flow creates a server-side challenge; hash OTPs, expire them, and enforce resend/attempt limits.
4. [Pending] Run a real end-to-end test using a dedicated test number only after secure hosting is configured.
5. [Blocked] Deploy only to a continuously running host with durable private storage and managed secrets. No free sleeping host is to be presented as reliable.
6. [Recommended production path] Use the official WhatsApp Business Platform authentication-template flow rather than a personal Linked Devices session.

## Local verification

Run with Node.js 22.13 or newer:

```sh
npm install
npm run check
npm test
```

The GitHub Actions workflow runs the syntax and unit checks. A green CI run does not prove a WhatsApp account can link; that requires a real QR scan and an end-to-end test after secure hosting is configured.

## Admin integration status

The admin UI contains QR pairing controls, and the deployed Supabase `admin-api` (active version 3) includes admin-only proxy actions:
- `whatsappStatus`
- `whatsappPairingStart`
- `whatsappQr`

The proxy requires these Supabase Edge Function secrets (never put them in Git):
- `WHATSAPP_GATEWAY_URL`: HTTPS base URL of the deployed gateway.
- `WHATSAPP_GATEWAY_TOKEN`: same random secret configured as `GATEWAY_ADMIN_TOKEN` on the gateway.

Those gateway secrets and URL are not configured, because there is no approved secure gateway host yet. Therefore the admin QR controls cannot connect. Do not scan a QR until the gateway is deployed with encrypted persistent storage and the Edge Function secrets are set.
