# PHOENIX AI COUNCIL

A mobile-first, zero-budget orchestration foundation for PHOENIX.

## Non-negotiable constraints
- No paid APIs, subscriptions, or paid hosting.
- No bank card requirement as a design assumption.
- Keep all work inside `PHOENIX/AI-COUNCIL/`; do not modify existing projects.
- Never store provider keys in Git. Configure secrets in the hosting dashboard.
- Never claim a consumer chat subscription is an API.

## Honest provider model
The free websites for Claude, Gemini, DeepSeek, and Qwen are not interchangeable with API access. A website login does not grant an automation API. Automatic model-to-model calls require a provider API that explicitly offers a free quota, or a separately hosted open model. Claude's consumer free plan does not include free Claude API usage. Gemini API has a free tier for eligible models and limits; check the current quota before use. Additional providers may be added only after their current free terms are verified.

## Architecture
- **Dashboard:** static mobile-first web UI.
- **Coordinator API:** Cloudflare Worker (request-driven; no always-on server process required).
- **Persistent task store:** Cloudflare D1 free tier.
- **Model adapters:** provider-specific adapters, enabled only when the user adds a valid free-tier API key.
- **Human review:** all repository writes and merges require explicit approval.
- **GitHub:** source control and optional issue/PR integration; never used as a substitute for model API access.

## Current status
This is the foundation, not a deployed live service. It becomes reachable after the user creates a Cloudflare account (free plan), creates a D1 database, configures the binding and secrets, and deploys the Worker. Cloudflare free quotas apply and can change.

## Planned endpoints
- `GET /api/health`
- `GET /api/tasks`
- `POST /api/tasks`
- `POST /api/tasks/:id/responses`
- `POST /api/tasks/:id/rounds`

## Security
Use a long random `ADMIN_TOKEN` Worker secret. Do not expose it in the browser bundle. The first release is a single-user private prototype; before public multi-user use, add proper user authentication, rate limiting, audit logs, and per-provider secret isolation.

## Deploy
See [DEPLOY.md](./DEPLOY.md).