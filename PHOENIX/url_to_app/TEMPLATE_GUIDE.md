# URL App Template Guide

A URL wrapper is useful for turning a website the user owns into an app-like experience. It does not convert arbitrary website code into native source.

## Before packaging

- Confirm the website owner permits app packaging.
- Verify that the site works on mobile and has responsive layouts.
- Check authentication, payment flows, downloads, external links and file uploads.
- Determine whether offline mode is genuinely supported by the website.
- Determine whether push notifications or background tasks need native services.

## Native wrapper requirements

A real production wrapper needs:
- explicit allowed-domain navigation policy;
- safe handling of external links and file downloads;
- correct Android back navigation;
- accessible loading, error and offline states;
- privacy policy and data safety disclosures;
- platform-specific permissions only when needed;
- app icon, splash screen, package identifier and versioning;
- tests on actual devices.

## Important distinction

A WebView shell loads the website. A Flutter or native rebuild recreates selected user experiences and requires implementation work. A URL by itself cannot reveal server-side source code, database schema, private APIs or proprietary assets.
