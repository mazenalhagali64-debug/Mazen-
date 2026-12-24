# PHOENIX CAR AI — Android host shell

This is a deliberately small Android application shell, not a finished vehicle assistant.

## Current scope
- Native Android application entry point.
- Minimal Arabic prototype screen with a **فحص توافق الجهاز** action.
- Read-only device profile: Android version/API, supported ABIs, total RAM, hardware and SoC model where available.
- Device profile deliberately excludes serial numbers, account data, location, and network identifiers; it is displayed locally and is not transmitted.
- Lifecycle bridge for foreground/background and Android memory-pressure callbacks.
- Release build enables code and resource shrinking.
- No microphone permission, always-on service, network permission, vehicle-control API, or undocumented vehicle integration is included.

## Build
Use JDK 17, Android SDK Platform 35, and Gradle 8.9 or a compatible Gradle 8.x distribution:

```sh
gradle assembleDebug
gradle assembleRelease
```

The Android host currently has no production ASR/TTS adapter. The lifecycle bridge is an integration boundary only. The Node engine remains independently tested.

## Size gate
The final acceptance check must include the expanded APK contents and every mandatory offline model asset installed alongside it. The complete installed footprint must never exceed 1 GiB (1,073,741,824 bytes), including the expanded APK and every mandatory offline model/runtime/front-end asset. CI also reserves 128 MiB for safety and fails closed if it cannot measure the expanded APK. This shell does not claim that a finished voice assistant currently meets the final runtime or device-compatibility requirements.
