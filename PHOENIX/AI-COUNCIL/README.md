# PHOENIX AI COUNCIL

A mobile-first, privacy-first AI collaboration workspace for ChatGPT and Claude.

**No API keys. No backend account. No paid hosting required for the basic workflow.**

The no-key edition coordinates two consumer AI websites through a transparent human-in-the-loop workflow:
1. Create a task in PHOENIX.
2. Copy a tailored prompt and open ChatGPT or Claude.
3. Paste each model's answer back into the council.
4. Generate a cross-review prompt so one model can critique both answers.
5. Generate a final-plan prompt, review the result, approve it, and export a Markdown report.
6. Generate a dedicated independent-review packet for Claude, then paste Claude's actual response into the review record.
7. Record verification evidence and unresolved risks before exporting the delivery report.

A normal ChatGPT or Claude website login does not grant API access. The app does not scrape private sessions, automate browser accounts, collect passwords, or pretend to call models in the background.

## Features
- Arabic RTL, responsive interface designed for phones first.
- Installable Progressive Web App when hosted over HTTPS.
- Offline app shell after first successful load.
- Local-only task and response storage using browser localStorage.
- Copy-ready prompts for independent proposals, peer review, and final planning.
- Export/import JSON backups and export Markdown task reports.
- Human approval marker before a plan is considered approved.
- Capability map that distinguishes the connected GitHub operator from Claude's manual review role.
- Portable Claude review packet generated from the current task, responses, and plan.
- Review evidence gate for independent review, test evidence, and unresolved risks.
- Markdown delivery report that explicitly distinguishes missing evidence from successful checks.
- No analytics, trackers, external fonts, or third-party JavaScript dependencies.

## Privacy and limitations
- Tasks and model responses stay in the current browser profile on the current device.
- The user chooses what to copy to an AI provider. Once text is pasted into ChatGPT or Claude, that provider's own privacy terms apply.
- Clearing browser data can erase local tasks. Export a backup periodically.
- No-key mode is semi-manual by design. It does not automatically make ChatGPT and Claude talk to each other.
- The app does not execute shell commands, edit repositories, or take external actions. It prepares and documents plans; the user performs or separately authorizes execution.
- Optional API adapters may be added later only for official provider APIs, with clear quota, privacy, and pricing disclosures.

## Run locally
Open the public/index.html file for a basic preview. For PWA installation and offline caching, serve the public folder over HTTPS or localhost.

## Deploy as a free public website
The repository includes a GitHub Pages workflow at .github/workflows/ai-council-pages.yml.
1. In repository Settings, enable Pages and select GitHub Actions as the build/deploy source.
2. Open Actions and select Publish PHOENIX AI COUNCIL to GitHub Pages.
3. Choose Run workflow.
4. The published app will be available under the repository GitHub Pages URL, in the PHOENIX/AI-COUNCIL/public subpath.

No Worker, D1 database, ADMIN_TOKEN, API key, or payment method is needed for this edition.

## Optional legacy backend
worker.js, schema.sql, and wrangler.toml are retained as an earlier server-backed prototype. The no-key PWA does not call that backend. Do not expose the legacy API publicly without a separate security review, authentication design, abuse controls, and migration plan.

## Development checks
Run node --check on public/app.js and public/sw.js. Validate public/manifest.webmanifest as JSON.

## License
MIT. See LICENSE.

## Multi-agent operating model

PHOENIX's target workflow is documented in [COUNCIL-OPERATING-MODE.md](./COUNCIL-OPERATING-MODE.md). It defines capability discovery, task delegation, repository implementation, independent review, verification gates, and evidence-based delivery.

**Current limitation:** this no-key browser edition does not automatically call Claude or ChatGPT, and it does not have access to their private website sessions. A generated prompt or review packet is a manual handoff, not proof that another model was consulted. The capability map reports only the tools and access available to the current operator; it does not inspect Claude account entitlements or private sessions. Automated delegation requires a real authorized provider integration; no passwords, session cookies, or private browser tokens should be collected.

The council must report unavailable integrations and unrun tests honestly, keep repository changes on a branch, and avoid declaring completion until the applicable review and verification gates are satisfied.

## Task orchestration engine

The browser app now loads a separate `public/engine.js` module. It provides deterministic, keyword-based task classification, suggested responsibility cards, a simple next-stage helper, and a delivery-record completeness checklist. This is intentionally a transparent rules engine: it does not inspect provider accounts, discover model tools, call Claude, or execute work autonomously. The current connected GitHub operator may separately perform authorized repository work in its own session. The engine's checklist checks whether evidence fields are populated, not whether the evidence is true or sufficient.

Development checks should include:

```sh
node --check public/engine.js
node --check public/app.js
node --check public/sw.js
python -m json.tool public/manifest.webmanifest >/dev/null
```


## Work packages and acceptance criteria

The task board can create four local work packages: scope and acceptance criteria, implementation, independent review, and verification/delivery. Each package has a suggested owner, a short description, an acceptance criterion, and a manually updated status (not started, in progress, blocked, done). Status changes are recorded in the task activity log and included in the delivery report. These are planning records only: a status marked done is not proof that the work was performed or that its acceptance criterion was satisfied. Claude remains a manual handoff and is never marked as having reviewed a task merely because a review package exists.


## Evidence-based delivery gate

Each work package now has a manually recorded evidence field. The delivery gate requires every generated package to be marked done and to contain a non-empty evidence note of at least 12 characters, alongside the plan, review record, verification notes, and risk record. The exported report includes the gate outcome and each package evidence note. This is a completeness check only: the app does not independently verify screenshots, commit URLs, test logs, reviewer identity, or whether a stated test truly passed. Never treat a typed evidence note as proof without checking its source.


## Local lessons memory

Users can record a lesson learned on a task. Lessons are stored only in the browser localStorage, included in the existing JSON backup, and surfaced in future prompt context when simple keyword overlap suggests relevance. Up to three matching lessons are suggested. This is transparent heuristic retrieval, not model training or automatic inference; users should verify that a past lesson applies before relying on it. Deleting a task deletes its lesson. No lesson is sent to a provider unless the user copies a prompt containing it.


## Structured review findings and repair loop
The review log records a finding ID, severity (critical/high/medium/low), affected file or area, finding, recommendation, and an optional linked work package. Findings move through open, in progress, ready for retest, verified, or dismissed with a reason. A finding cannot be saved as verified without a retest note of at least 12 characters, and cannot be dismissed without a reason of at least 12 characters. The delivery gate requires every recorded finding to be verified or dismissed with its required note. These are input-completeness controls only: the app does not independently validate the truth of a retest note, the actual code change, or the adequacy of a dismissal. Findings and their notes are included in the Markdown delivery report and the existing JSON backup. Claude review packets include the current finding list so Claude can challenge it independently.
