# PHOENIX — Universal App Factory

PHOENIX is being developed as a multi-platform app factory, controlled from an Android-first workspace. Its goal is to help beginners and developers create, edit, inspect, test, build and export real software projects.

## Target platforms

- Android: APK / AAB
- iPhone and iPad: iOS / iPadOS IPA
- Windows: EXE application bundle / MSIX packaging
- macOS: APP / DMG packaging
- Linux: Linux bundle / AppImage / DEB / RPM packaging
- Web: static web build / PWA

The first shared application blueprint is Flutter, whose single source project can target all six platform families. Platform-specific plugins and native integrations still need compatibility checks.

See [PLATFORM_SUPPORT.md](PLATFORM_SUPPORT.md) and [platforms.json](platforms.json) for the target matrix and actual build-host requirements.

## Universal starter blueprint

A minimal Flutter project template is available at [blueprints/flutter_universal](blueprints/flutter_universal). It includes an editable Material 3 starter screen, project manifest and build instructions. It is source code, not a prebuilt installer.

Important build constraints:
- Android builds require Flutter and the Android SDK.
- iOS/iPadOS and macOS builds require macOS and Xcode; distribution signing requires Apple credentials.
- Windows builds require Windows and Visual Studio C++ build tools.
- Linux builds require Linux toolchains and libraries.
- AppImage, DEB, RPM, MSIX and DMG packaging may require additional packaging steps.

The Android phone app can manage and edit source projects and can trigger remote builds. It cannot replace Apple's macOS/Xcode toolchain or every desktop platform SDK.

## Android PHOENIX control app — source status

The native Android app currently contains:
- Kotlin + Jetpack Compose Material 3 interface.
- Home, projects, file workspace and text editor areas.
- Local project records.
- Android Storage Access Framework folder access.
- Folder navigation, file/folder creation, text-file editing and saving.

The existing Android APK inspection work is still limited to metadata and ZIP-level inspection. Full binary manifest decoding, DEX decompilation, APK modification, rebuild and signing are not complete.

## Build verification policy

A target is marked **built** only after its CI job succeeds and the expected non-empty artifact is verified. Source files and build instructions are not proof of a successful build. The current Flutter starter has not yet been compiled or tested by CI.

## Android app build

The Android control app has a GitHub Actions workflow at `.github/workflows/phoenix-android.yml`. Open Actions, select **PHOENIX Android Build**, run it on `phoenix/bootstrap-v0.1`, then download the artifact only if the workflow succeeds.

## Project isolation

All PHOENIX app files and blueprints are kept inside `PHOENIX/`. The only repository-level workflow intended for this project is `.github/workflows/phoenix-android.yml`. Existing projects elsewhere in the repository must remain untouched.


## URL-to-App Factory (new module)

The `url_to_app/` folder defines the URL-to-app packaging workflow, sample project configuration and wrapper requirements. It distinguishes PWA packaging, WebView wrapping, Flutter shells and native rebuild briefs. A URL wrapper loads a site; it does not recover the site's private source code or backend.

Before this can be advertised as a working feature, PHOENIX still needs a URL inspection service, safe URL validation/redirect handling, an Android UI flow, generated wrapper source, preview/testing and verified per-platform build artifacts. See [URL-to-App documentation](url_to_app/README.md).
