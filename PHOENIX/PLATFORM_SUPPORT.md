# PHOENIX Universal Platform Strategy

PHOENIX is a multi-platform application factory. The first shared application target is Flutter because one Dart codebase can target Android, iOS, Windows, macOS, Linux and Web.

## Supported targets and actual build environments

| Target | Build output | Required build host/toolchain |
|---|---|---|
| Android | APK / AAB | Linux, Windows or macOS + Flutter + Android SDK |
| iOS / iPadOS | IPA / Xcode archive | macOS + Xcode; signing requires Apple certificates/profiles |
| Windows | EXE application bundle / MSIX packaging | Windows + Visual Studio C++ build tools |
| macOS | .app / .dmg packaging | macOS + Xcode |
| Linux | Linux application bundle; AppImage/DEB/RPM packaging is a separate packaging step | Linux + required system libraries and packaging tools |
| Web | Static web build / PWA packaging | Any supported host + Flutter Web |

A phone can edit project files, manage source code and trigger remote builds. An Android phone alone cannot produce signed iOS/macOS applications or replace the platform-specific Apple toolchain.

## Product rules

1. Never show a target as "built" until its build job succeeds and an artifact is present.
2. Keep the user's source project exportable and independent of PHOENIX.
3. Show build logs, toolchain versions, artifact names, checksums and failure reasons.
4. Signing credentials must be supplied by the project owner through protected secrets; never commit them.
5. Platform support is per-target and per-template, not a promise that every plugin works on every OS.

## First implementation milestone

The repository includes a Flutter universal starter blueprint and a machine-readable target matrix. The Android PHOENIX app remains the mobile control centre; the blueprint is a separate generated project template.
