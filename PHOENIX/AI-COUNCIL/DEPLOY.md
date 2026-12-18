# Deploy PHOENIX AI COUNCIL from a phone

This deploy uses Cloudflare Workers + D1. The free plan currently lists 100,000 Worker requests/day; D1 free quotas include daily read/write limits and 5 GB total storage. These are quotas, not an uptime guarantee. Verify current terms before deploying.

## 1. Create a free Cloudflare account
Open https://dash.cloudflare.com/sign-up and choose the Free plan. Do not add a payment method or upgrade. If the signup flow asks for a card, stop; do not enter payment details.

## 2. Create the D1 database
In the Cloudflare dashboard:
1. Open Workers & Pages.
2. Open D1 SQL Database.
3. Create a database named `phoenix-ai-council`.
4. Open its Console and run the contents of `schema.sql`.
5. Copy the database ID.

## 3. Deploy the Worker
The source is in this folder. Cloudflare's dashboard deployment flow may vary. If using the online editor:
1. Create a Worker named `phoenix-ai-council`.
2. Paste `worker.js` into the Worker editor.
3. Add a D1 binding named `DB` and select the database created above.
4. Add a secret named `ADMIN_TOKEN` containing a long random value. Keep it private.
5. Deploy and copy the Worker HTTPS URL.

For the static dashboard, upload the `public` directory as Worker static assets or deploy this folder through the supported Workers & Pages Git integration. Do not publish the admin token in HTML or JavaScript.

## 4. Important limitations
- Cloudflare Workers are request-driven serverless functions, not a continuously running n8n server.
- This project does not pretend to be n8n. The Claude n8n connector expects an actual n8n MCP endpoint. A custom MCP endpoint is a separate future component and must implement MCP transport and authentication correctly.
- A Claude/DeepSeek consumer chat account cannot be called as an API just because it has a website login.
- Gemini API has an official free tier for eligible models, with rate limits. Check current availability and terms in Google AI Studio.
- Do not add paid billing. If a provider requires payment details, leave that provider disabled.

## 5. First verification
Open `https://YOUR-WORKER.workers.dev/api/health`. It should return JSON with `ok: true` and `storage: true` after the D1 binding is configured.