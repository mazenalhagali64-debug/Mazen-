# PHOENIX CAR AI — resource and power policy

Updated: 2026-12-24

## Hard installation limit

The complete installed assistant must **never exceed 1 GiB (1,073,741,824 bytes)**. This is a hard maximum, not a target to exceed. The measured total includes the expanded APK, native runtime libraries packaged in it, and every mandatory installed model and tokenizer/front-end asset.

The CI size audit fails if the measured or conservatively reserved total exceeds 1 GiB. Optional models must not be installed together if that would exceed the limit. Prefer one strong ASR and one suitable TTS model over duplicate alternatives.

Published model sizes are estimates. Before release, replace estimates with exact downloaded file sizes and include all required assets under android/app/build/runtime-models/. CI adds a 128 MiB safety reserve before enforcing the 1 GiB hard maximum.

Storage size is separate from runtime RAM. RAM, CPU, temperature, cold-start time, response latency, and available storage must be measured on the actual Changan X5 Plus head unit. A model that fits storage is not automatically suitable for the device's RAM.

## Runtime design

1. **Small deterministic core:** normalization, context, intent routing, and safety checks stay lightweight. Do not run a general-purpose language model continuously.
2. **Explicit activation:** prototype speech capture starts only after a clear user action. A wake-word listener is a separate optional experiment and is not enabled by default.
3. **Lazy ASR:** load the offline recognizer only after activation and when an utterance is ready.
4. **Lazy TTS:** load the speech synthesizer only when a spoken reply is required.
5. **One inference at a time:** serialize ASR and TTS on constrained head units.
6. **Release on idle / memory pressure:** unload TTS first, then ASR. The Android host calls lifecycle hooks when its idle timer expires or Android reports memory pressure.
7. **Short audio buffers:** Android adapters must use bounded PCM chunks and avoid retaining old recordings or transcripts.
8. **No cloud fallback:** speech processing remains local.
9. **Factory assistant remains untouched:** do not replace the vehicle's factory voice assistant or intercept undocumented controls.

## Runtime governor

The runtime-governor module provides a tested lifecycle contract:
- wake marks the assistant session active without loading either model.
- Recognition and synthesis load their offline adapter on first use.
- Subsequent calls reuse the model during the active session.
- Memory trimming unloads TTS then ASR when no inference is running.
- Sleep unloads both models.
- Concurrent inference is rejected instead of competing for CPU and RAM.

This is orchestration logic, not yet a native Android service. The Android host still needs to connect app lifecycle, explicit microphone permission and activation, audio routing, and actual ASR/TTS adapters.

## Acceptance gates

- Expanded APK plus all mandatory installed models/assets: **at or below 1 GiB**.
- CI must fail on any measured/reserved total above 1 GiB.
- Keep a practical storage safety margin.
- Actual peak RAM and CPU measured on the head unit, with safe headroom.
- No model loaded while sleeping.
- No more than one inference task at once.
- Memory-pressure and sleep callbacks release model memory.
- Arabic/Syrian phrase accuracy and response latency measured in a real cabin.
- No vehicle action executed unless an official, documented, authorized interface is independently verified.

## Important distinction

The current repository contains runtime policy and test doubles. It does **not** yet contain production Android microphone integration, real ASR/TTS model binaries, or a finished voice assistant. Those must be added and measured separately.
