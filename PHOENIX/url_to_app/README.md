# PHOENIX URL-to-App Factory

This module defines the first safe URL-to-app workflow.

## User flow

1. User enters an HTTPS website URL.
2. PHOENIX validates the URL and inspects public page metadata (title, description, viewport, manifest, icons, canonical URL and basic response headers).
3. User chooses a packaging strategy:
   - **PWA package**: keep the website as a web application and prepare installable web metadata where the site owner can configure it.
   - **WebView shell**: create a native wrapper project that loads the website. This is not a full native rewrite and requires network access unless offline assets are added.
   - **Flutter shell**: create a Flutter project with a configurable in-app browser view. Plugin availability and platform permissions must be checked for each target.
   - **Native rebuild brief**: generate a project specification and starter UI plan; a URL alone cannot reconstruct a website's private backend or original source code.
4. User previews the result and edits app name, icon, colors, navigation, permissions and offline behavior.
5. PHOENIX creates an exportable source project.
6. User requests builds for supported targets. Each build runs on the correct host and uploads a real artifact only on success.

## URL safety requirements

- Accept HTTPS by default; HTTP requires an explicit warning/confirmation.
- Reject localhost, private IP ranges, link-local addresses, file URLs, custom schemes and embedded credentials.
- Revalidate DNS and redirects at every fetch to mitigate SSRF and DNS rebinding.
- Limit redirects, response size, fetch duration and content types.
- Never execute arbitrary remote scripts on the PHOENIX server.
- Treat page metadata and fetched content as untrusted input.
- Do not bypass authentication, paywalls, DRM or access controls.
- Ask the user to confirm they own or have permission to package the site.
- Do not silently collect cookies, credentials or user data.

## Platform outputs

The module uses the universal target matrix in ../platforms.json. URL packaging does not remove platform build requirements:
- Android APK/AAB: Android SDK.
- iOS IPA: macOS/Xcode and Apple signing for distribution.
- Windows: Windows runner and Windows packaging/signing as required.
- macOS: macOS/Xcode; notarization requires Apple credentials.
- Linux: Linux runner and extra AppImage/DEB/RPM packaging tools.
- Web/PWA: web build and valid manifest/service worker configuration.

## Current implementation status

This commit adds the workflow specification and starter template contract. It does not yet include a deployed URL inspection backend, a running website fetcher, a UI screen, or a compiled installer. Those are separate implementation milestones.
