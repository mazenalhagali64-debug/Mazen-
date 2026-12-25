# PHOENIX LINK LAB — School Device Portal

A transparent school-owned Android device check-in/check-out portal.

## Scope
- Device inventory and handover records.
- Basic browser/device diagnostics displayed locally to the operator.
- Clear notice describing data collection.
- No covert camera, microphone, location, background recording, fingerprinting, or student tracking.
- Camera, microphone, and location capture are not implemented. Any future media feature must be a separate, clearly explained workflow with appropriate guardian/school authorization and an explicit user action.

## Deploy
This is a static prototype suitable for GitHub Pages or another static HTTPS host.

## Telegram
Never put a Telegram bot token in client-side code or commit it to GitHub. A future server-side integration must use environment secrets and a clearly defined notification purpose.

## Data protection
Use school asset IDs rather than student names where possible. Restrict access to authorized staff, define retention periods, and follow applicable child-data protection requirements.
