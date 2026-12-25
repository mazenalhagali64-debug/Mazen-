# PHOENIX Telegram notifier

This Cloudflare Worker sends **device asset ID, handover/return action, and timestamp only** to one configured Telegram chat. It does not collect camera, microphone, student names, or location data.

## Required secrets (never commit these)
- `TELEGRAM_BOT_TOKEN`: token from BotFather.
- `TELEGRAM_CHAT_ID`: the administrator's Telegram chat ID.
- `PHOENIX_API_KEY`: a long random key used by the PHOENIX page to authenticate notification requests.

Set them with Wrangler:
```sh
npx wrangler secret put TELEGRAM_BOT_TOKEN
npx wrangler secret put TELEGRAM_CHAT_ID
npx wrangler secret put PHOENIX_API_KEY
```

Set `ALLOWED_ORIGIN` in `wrangler.toml` to the exact HTTPS origin of the deployed PHOENIX page, then deploy:
```sh
npx wrangler deploy
```

The deployed Worker URL must be configured in the PHOENIX page. Do not publish the API key in a public repository. Use a private deployment configuration and rotate the key if it is exposed.

## Endpoint
- `GET /health`: basic service health.
- `POST /notify`: authenticated JSON body:
```json
{"assetId":"SCH-TAB-014","action":"تسليم","time":"2026-12-25T18:00:00.000Z"}
```
Send header `X-Phoenix-Key: YOUR_SECRET`.

The endpoint accepts only a device asset ID and one of the two allowed movement labels. It does not accept media, names, or location.
