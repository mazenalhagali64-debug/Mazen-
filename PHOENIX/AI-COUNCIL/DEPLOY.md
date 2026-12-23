# Publish PHOENIX AI COUNCIL from GitHub

This guide publishes the no-key PWA as a static site. It does not require a Cloudflare account, database, API key, payment card, or local computer.

## One-time repository setup
1. Open repository Settings.
2. Open Pages.
3. Under Build and deployment, choose GitHub Actions as the source.
4. Save the setting.

## Publish
1. Open the Actions tab.
2. Select Publish PHOENIX AI COUNCIL to GitHub Pages.
3. Select Run workflow and confirm.
4. Wait for the workflow to finish successfully.
5. Open the Pages URL shown in the deployment job summary.

The app is published from PHOENIX/AI-COUNCIL/public. It is designed to work under a repository subpath and registers its service worker relative to that path.

## Use on Android
1. Open the published HTTPS address in Chrome.
2. Use the browser menu and choose Install app or Add to Home screen when offered.
3. Start PHOENIX from its home-screen icon.
4. Create a task, copy a prompt, open the selected AI website, and paste the answer back into the council.

## Important
- No-key mode is a guided manual bridge. The app cannot silently call consumer ChatGPT or Claude accounts.
- Never paste passwords, session cookies, or private login tokens into PHOENIX.
- Tasks are saved only in the browser on the device. Use the backup option to export a JSON backup before changing phones or clearing browser data.
- The GitHub Pages workflow is manually triggered; publishing requires the repository owner to enable Pages and run it.
- Optional server/API integrations are not part of this release.