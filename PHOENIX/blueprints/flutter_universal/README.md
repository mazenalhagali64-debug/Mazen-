# PHOENIX Flutter Universal Blueprint

This is a minimal, editable Flutter starter intended to be copied into a user's new project.

## Targets

- Android: APK and AAB
- iOS / iPadOS: IPA (requires macOS and Xcode; signing credentials for distribution)
- Windows: Windows application bundle (MSIX packaging is an additional step)
- macOS: .app (DMG packaging is an additional step)
- Linux: Linux application bundle (AppImage/DEB/RPM packaging is an additional step)
- Web: static web build; PWA configuration can be added when requested

## Build commands

Run these from the project directory on a machine with Flutter installed:

```sh
flutter pub get
flutter analyze
flutter test
flutter build apk
flutter build appbundle
flutter build ios
flutter build windows
flutter build macos
flutter build linux
flutter build web
```

Only run a platform's command on a supported host with its required SDK installed. For example, iOS and macOS builds require macOS and Xcode. These commands are instructions, not evidence that an artifact has already been built.

## Current status

The starter source is committed in the PHOENIX repository. It has not yet been compiled or tested by CI.
