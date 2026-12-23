# PHOENIX CAR AI — resource and power policy

Updated: 2026-12-23

## Hard installation limit

The complete installed assistant must remain below **300 MiB**. This is a hard acceptance limit, not a model-size guess. The release build must report the measured APK plus installed model assets. Model files are not accepted into a release until their actual byte sizes are recorded and the complete total passes the budget check.

The 300 MiB storage limit is separate from runtime RAM. RAM, CPU, temperature, cold-start time, and response latency must be measured on the actual Changan X5 Plus head unit. No RAM figures are claimed yet.

## Runtime design

1. **Small deterministic core:** normalization, context, intent routing, and safety checks stay in lightweight code. Do not run a general-purpose language model continuously.
2. **No always-on full ASR:** the host wakes the assistant from an approved event or explicit user action. A wake-word listener is a separate optional experiment and is not enabled by default.
3. **Lazy ASR:** load the offline recognizer only after activation and when an utterance is ready.
4. **Lazy TTS:** load the speech synthesizer only when a spoken reply is required.
5. **One inference at a time:** do not run ASR and TTS concurrently on the constrained profile.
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

This is orchestration logic, not yet a native Android service. The Android host still needs to connect app lifecycle, memory callbacks, microphone routing, and actual sherpa-onnx adapters.

## Acceptance gates

- Total installed APK plus all mandatory model assets: **under 300 MiB**.
- Actual peak RAM and CPU measured on the head unit, with agreed safety headroom.
- No model loaded while sleeping.
- No more than one inference task at once.
- Memory-pressure and sleep callbacks release model memory.
- Arabic/Syrian phrase accuracy and response latency measured in a real cabin.
- No vehicle action executed unless an official, documented, authorized interface is independently verified.

## Important distinction

The current repository contains runtime policy and test doubles. It does **not** yet contain production Android microphone integration, real ASR/TTS model binaries, or a built APK. Those must be added and measured separately.
