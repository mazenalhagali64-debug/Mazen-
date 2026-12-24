# PHOENIX CAR AI — Status

Updated: 2026-12-24

## Current milestone

Foundation, deterministic Syrian-Arabic intent prototype, and minimal Android host shell are committed on `car-ai/offline-foundation-v1`.

Implemented:
- Product vision, driver-domain map, safety boundaries, and read-only Android inventory helper.
- Arabic/Syrian phrase normalizer, deterministic intent router, intent catalogue, and offline tests. Coverage includes windows, climate (fan, recirculation, outside-air intake, defrost, temperature), media source and now-playing requests, radio station names, and read-only vehicle-status request intents for doors, tyre pressure, and lighting.
- Local conversation manager for greetings, thanks, farewells, clarification, cancellation, correction, and navigation confirmation proposals.
- Welcome coordinator for trusted driver-door, head-unit-start, and steering-wheel voice-key events; no direct sensor integration yet.
- Offline speech pipeline orchestration contract and tests. This is not a production ASR/TTS implementation.
- Lazy runtime governor contract: one inference at a time, load on demand, memory trimming and sleep/unload policy.
- Minimal native Android shell, local device compatibility diagnostics, device-profile copy button, and Android lifecycle memory bridge.
- CI Android debug build, expanded APK measurement, planned-model reservation, and debug APK artifact upload.

Not implemented:
- Production offline speech-to-text engine or Android microphone capture.
- Production offline Arabic/Syrian text-to-speech engine.
- Native sherpa-onnx runtime integration.
- Always-listening wake word.
- Trusted vehicle door event integration.
- Authorized vehicle controls or real navigation handoff.
- Release APK and measured runtime RAM/latency/installed footprint on the target head unit.

## Latest verified CI evidence (2026-12-24)

Workflow run **51573087664** for commit `e920c9c343aee1a342c920aafb846e183dace7de` completed successfully:
- `engine-tests`: success.
- `android-shell-build`: success.
- Local engine suite on the fetched branch: **66 tests passed, 0 failed**.

Measured size audit:
- Debug APK compressed size: **820,317 bytes**.
- Expanded APK contents: **2,383,917 bytes**.
- Planned model reservation: **199,000,000 bytes** (Moonshine Arabic ASR candidate 142,000,000 + Nabra Arabic MSA TTS candidate 57,000,000).
- Downloaded model files in CI: **0 bytes**.
- Enforced total: **201,383,917 / 314,572,800 bytes**, reported as **192.05 / 300 MiB**.
- Result: **SIZE AUDIT PASSED**.

The audit is a budget gate using expanded APK contents plus the larger of planned/downloaded model assets. It does not measure the installed footprint on the actual head unit or runtime RAM. The APK currently contains the minimal host shell, not production speech engines.

Debug artifact:
- Name: `phoenix-car-ai-debug-apk`
- Artifact ID: `17761149690`
- Artifact ZIP size: **813,309 bytes**.
- Uploaded successfully; expires **2026-12-31 11:15 UTC**.
- Workflow: https://github.com/mazenalhagali64-debug/Mazen-/actions/runs/51573087664
- Artifact: https://github.com/mazenalhagali64-debug/Mazen-/actions/runs/51573087664/artifacts/17761149690

## Speech model decision

- Moonshine Base Arabic quantized is an ASR evaluation candidate (~142 MB); Syrian colloquial accuracy is not validated.
- Nabra 82M Arabic INT4 is a TTS evaluation candidate (~57 MB); its documented voice is Modern Standard Arabic, not Syrian dialect.
- Neither model nor the sherpa-onnx native runtime is integrated yet.
- Do not claim a Syrian voice or production offline speech until tested on representative Syrian phrases and the actual vehicle head unit.

## Resource and safety policy

- Hard target: complete app plus mandatory model assets strictly below 300 MiB.
- Do not ship unused Android ABIs; determine the head-unit ABI before adding native libraries.
- Keep the deterministic core lightweight; no always-running general-purpose LLM.
- Load ASR/TTS on demand and unload under memory pressure.
- No cloud fallback; inference remains local after model assets are installed.
- Prototype activation remains explicit; no always-on microphone or wake-word service.
- Preserve the factory voice assistant and steering-wheel behavior.
- Vehicle actions remain unavailable until official, authorized interfaces are identified and validated. Never guess a command or execute an uncertain action.

## Next implementation steps

1. Obtain a verified, read-only device profile from the exact Changan X5 Plus head unit: Android/API level, ABI, RAM, SoC, and available storage.
2. Inspect the exact sherpa-onnx Android artifact, ABI-specific native libraries, APIs, and license before adding it.
3. After explicit approval, add a foreground-only microphone capture path with clear permission handling; no background listening by default.
4. Integrate the smallest compatible ASR/TTS pair behind the existing tested contracts, with actual model files accounted for in the 300 MiB gate.
5. Benchmark Syrian colloquial recognition, cabin-noise accuracy, TTS intelligibility, cold start, latency, peak RAM, and complete installed footprint on the actual head unit.
6. Only then proceed to authorized vehicle event and control integration without disturbing factory systems.

## Current blocker

The exact head-unit profile has not yet been collected. Until that is available, selecting an ABI or bundling native speech libraries would be guesswork and could waste the size budget or make the APK incompatible.
