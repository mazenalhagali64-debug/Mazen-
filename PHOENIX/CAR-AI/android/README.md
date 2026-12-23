# PHOENIX CAR AI — Android host shell

This is a deliberately small Android application shell, not a finished vehicle assistant.

## Current scope
- Native Android application entry point.
- Minimal Activity UI with no third-party runtime dependencies.
- Lifecycle bridge for foreground/background and Android memory-pressure callbacks.
- Release build enables code and resource shrinking.
- No microphone permission, always-on service, network permission, vehicle-control API, or undocumented CAN/vehicle integration is included.

## Build
Use JDK 17, Android SDK Platform 35, and Gradle 8.9 or a compatible Gradle 8.x distribution:

```sh
gradle assembleDebug
gradle assembleRelease
```

The Android host currently has no production ASR/TTS adapter. The lifecycle bridge is an integration boundary only. The Node engine remains independently tested.

## Size gate
The final acceptance check must include the release APK and every mandatory offline model asset installed alongside it. The complete installed footprint must remain below 300 MiB. This shell does not claim that the finished assistant currently meets that limit.
