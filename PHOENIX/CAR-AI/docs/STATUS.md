# PHOENIX CAR AI — Status

Updated: 2026-12-24 (latest execution-gate update)

## Current milestone

Foundation, deterministic Syrian-Arabic intent prototype, and minimal Android host shell are committed on `car-ai/offline-foundation-v1`.

Implemented:
- Product vision, driver-domain map, safety boundaries, and read-only Android inventory helper.
- Arabic/Syrian phrase normalizer, deterministic intent router, intent catalogue, and offline tests. Coverage includes windows, climate (fan, recirculation, outside-air intake, defrost, temperature), media source and now-playing requests, radio station names, and read-only vehicle-status request intents for doors, tyre pressure, and lighting.
- Local conversation manager for greetings, thanks, farewells, clarification, cancellation, correction, and navigation confirmation proposals.
- Welcome coordinator for trusted driver-door, head-unit-start, and steering-wheel voice-key events; no direct sensor integration yet.
- Offline speech pipeline orchestration contract and tests, including awaited asynchronous conversation responses. This is not a production ASR/TTS implementation.
- Allow-listed vehicle command executor contract with explicit OEM authorization, `control_verified` capability gating, adapter identity matching, and post-command read-back verification. Unit tests cover rejected, unsupported, failed, and unverified commands. This is an execution safety boundary only; no real Changan adapter is connected.
- Lazy runtime governor contract: one inference at a time, load on demand, memory trimming and sleep/unload policy.
- Minimal native Android shell, local device compatibility diagnostics, device-profile copy button, and Android lifecycle memory bridge.
- CI Android debug build, expanded APK measurement, planned model/runtime reservation, 128 MiB safety reserve, and debug APK artifact upload.

Not implemented:
- Production offline speech-to-text engine or Android microphone capture.
- Production offline Arabic/Syrian text-to-speech engine.
- Native sherpa-onnx runtime integration.
- Always-listening wake word.
- Trusted vehicle door event integration.
- Connected/authorized Changan vehicle-control adapter or real navigation handoff. The executor is currently adapter-ready only.
- Release APK and measured runtime RAM/latency/installed footprint on the target head unit.

## Latest verified CI evidence (2026-12-24)

Workflow run **51617951959** for the execution-gate tests completed successfully:
- `engine-tests`: success, including the new vehicle-executor tests.
- `android-shell-build`: success, including debug APK build and hard size audit.
- Debug APK artifact uploaded successfully.

Run: https://github.com/mazenalhagali64-debug/Mazen-/actions/runs/51617951959

The verified scope is still the Android shell and local engine contracts. It does not establish a working OEM vehicle adapter, microphone/ASR/TTS integration, or control of the physical car.

## Speech engine evaluation

- Moonshine Base Arabic quantized is an ASR evaluation candidate (~142 MB); Syrian colloquial accuracy is not validated.
- Tiny-Voca Neural Levantine is a TTS evaluation candidate (~27.5 MB ONNX graph); its CATT/eSpeak front-end and all runtime assets must also be counted and license-reviewed.
- Official sherpa-onnx Android documentation confirms local ASR/TTS support and Kotlin/Java APIs. One documented arm64 build reports about 15 MB ONNX Runtime plus 3.7 MB sherpa JNI libraries; these are provisional reference figures, not measured project dependencies.
- The exact head-unit ABI must be identified before packaging native libraries. Only the required ABI should be included.
- No speech model or native runtime is integrated yet.

## Resource and safety policy

- Hard maximum: **1 GiB (1,073,741,824 bytes)** for expanded APK contents plus all mandatory model/runtime assets.
- CI adds a **128 MiB safety reserve** and fails if the total exceeds 1 GiB.
- Do not ship unused Android ABIs; determine the head-unit ABI before adding native libraries.
- Keep the deterministic core lightweight; no always-running general-purpose LLM.
- Load ASR/TTS on demand and unload under memory pressure.
- No cloud fallback; inference remains local after model assets are installed.
- Prototype activation remains explicit; no always-on microphone or wake-word service.
- Preserve the factory voice assistant and steering-wheel behavior.
- Vehicle actions remain unavailable until official, authorized interfaces are identified and validated. Never guess a command or execute an uncertain action.

## Next implementation steps

1. Obtain a verified, read-only device profile from the exact Changan X5 Plus head unit: Android/API level, ABI, RAM, SoC, and available storage.
2. Pin and inspect the exact sherpa-onnx Android release, ABI-specific native libraries, APIs, and license; measure the actual library bytes.
3. Validate a compatible Tiny-Voca ONNX + CATT/eSpeak Android pipeline, including licensing and every required asset.
4. Add a foreground-only press-to-talk microphone path with clear permission handling; no background listening by default.
5. Integrate the selected ASR/TTS pair behind the existing tested contracts, with every actual asset included in the hard 1 GiB audit.
6. Benchmark Syrian colloquial recognition, cabin-noise accuracy, TTS intelligibility, cold start, latency, peak RAM, and complete installed footprint on the actual head unit.
7. Only then proceed to authorized vehicle event and control integration without disturbing factory systems.

## Current blocker

The exact head-unit profile has not yet been collected. Until that is available, selecting an ABI or bundling native speech libraries would be guesswork and could waste the size budget or make the APK incompatible.


## Changan X5 Plus OEM compatibility assessment

A source-backed compatibility assessment was added at `docs/CHANGAN-X5-PLUS-COMPATIBILITY.md`. Changan's public X5 Plus specifications list factory phone connectivity and, on selected trims, Huawei HiCar / ICCOA Carlink. Changan also has a Connect X developer portal with SDK/API resources, but public material reviewed does not confirm that this X5 Plus head unit is an eligible Connect X target or expose an authorized X5 Plus vehicle-control SDK. Therefore no proprietary SDK or undocumented vehicle interface has been bundled. The assessment records the phone-projection route separately from unverified native APK installation and vehicle APIs.

## Current blocker

The exact X5 Plus generation/trim, market, head-unit software build, and read-only device profile have not yet been confirmed. Changan must also confirm Connect X eligibility and provide the matching licensed SDK package before proprietary integration. Until then, selecting native SDK artifacts or vehicle APIs would be guesswork and could make the APK incompatible. The Android shell remains separate and factory functions are preserved.


## Munsit Edge vendor gate (2026-12-24)

Munsit Edge is publicly announced as an on-device Arabic STT product with Android SDK availability, but the SDK itself, API documentation, supported ABIs, Android 9 compatibility, and exact installed footprint are not publicly downloadable in the reviewed material. The published Munsit terms make on-premises deployment subject to an Order Form and specify that air-gapped/no-egress operation must be included with an offline licensing/update mechanism. Therefore Munsit Edge is a vendor candidate, not an integrated dependency. No microphone permission or live recording is enabled. Integration remains blocked until an authorized SDK package and written offline deployment entitlement are available and pass the project tests.

The currently successful APK remains a visual Android shell only. The orb is animated but decorative; it does not listen, transcribe, or speak. Do not install it as a finished assistant.
