# PHOENIX CAR AI — Status

Updated: 2026-12-24

## Current milestone

Foundation and minimal Android host shell are committed on `car-ai/offline-foundation-v1`.

Implemented:
- Product vision, driver-domain map, safety boundaries, and read-only Android inventory helper.
- Arabic/Syrian phrase normalizer, deterministic intent router prototype, intent catalogue, and Node tests. Recent climate coverage includes fan-off, air recirculation, outside-air intake, climate status, defrost, and numeric temperature requests using Arabic or Western digits. The local engine suite now has 49 passing tests.
- Local conversation manager for greetings, thanks, farewells, clarification, cancellation, correction, and navigation confirmation proposals.
- Welcome coordinator for trusted driver-door, head-unit-start, and steering-wheel voice-key events; no direct sensor integration yet.
- Offline speech pipeline orchestration contract and tests. This is not a production ASR/TTS implementation.
- Lazy runtime governor contract: one inference at a time, load on demand, memory trimming and sleep/unload policy.
- Minimal native Android shell, local device compatibility diagnostics, device-profile copy button, and Android lifecycle memory bridge.
- CI Android debug build, expanded APK measurement, planned-model reservation, and 7-day debug APK artifact upload.

Not implemented:
- Production offline speech-to-text engine or Android microphone capture.
- Production offline Arabic/Syrian text-to-speech engine.
- Native sherpa-onnx runtime integration.
- Always-listening wake word.
- Trusted vehicle door event integration.
- Authorized vehicle controls or real navigation handoff.
- Release APK and measured runtime RAM/latency on the target head unit.

## Latest verified CI evidence (2026-12-24)

Workflow run **51570081561** for commit `605837c7fe725eac963fa1be8192ded7425201ed` completed successfully. A later engine-only validation for the temperature-intent changes also passed in workflow run **51570760961**; its Android build was still running when this status was updated.

Both jobs passed:
- `engine-tests`: catalogue validation, offline intent tests (46 passing locally on the connected Linux Mint laptop), and engine syntax checks.
- `android-shell-build`: Android SDK setup, Gradle debug build, expanded APK size audit, and debug APK artifact upload.
- The previous Kotlin `copyButton` unresolved-reference error is fixed; the Android build now succeeds.

Measured size audit:
- Debug APK compressed size: **820,317 bytes** (measured in the prior size-audit run); artifact ZIP size: **813,311 bytes**.
- Expanded APK contents: **2,383,917 bytes**.
- Planned model reservation: **199,000,000 bytes** (Moonshine Arabic ASR candidate 142,000,000 + Nabra Arabic MSA TTS candidate 57,000,000).
- Downloaded model files in CI: **0 bytes**.
- Enforced total: **201,383,917 / 314,572,800 bytes**, reported as **192.05 / 300 MiB**.
- Result: **SIZE AUDIT PASSED**.

The audit is a budget gate using expanded APK contents plus the larger of planned model reservation or downloaded model files. It does not yet measure an installed app on the actual head unit or runtime RAM. Published model sizes are planning estimates, not measured downloads.

Debug artifact:
- Name: `phoenix-car-ai-debug-apk`
- Artifact ID: `17759914763`
- Uploaded successfully; expires **2026-12-31 10:56 UTC**.
- Workflow: https://github.com/mazenalhagali64-debug/Mazen-/actions/runs/51570081561
- Artifact download: https://github.com/mazenalhagali64-debug/Mazen-/actions/runs/51570081561/artifacts/17759914763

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
- Prototype activation remains explicit; no always-on microphone or wake-word service yet.
- Preserve the factory voice assistant and steering-wheel behavior.
- Vehicle actions remain unavailable until official, authorized interfaces are identified and validated. Never guess a command or execute an uncertain action.

## Next implementation steps

1. Confirm the head-unit ABI and Android/runtime compatibility from a verified device profile.
2. Inspect the exact sherpa-onnx Android artifact, ABI-specific native libraries, APIs, and license before adding it.
3. Build an explicit-activation microphone capture path with clear permission handling and no background listening.
4. Integrate the smallest compatible ASR/TTS pair behind the existing tested contracts, with actual model files accounted for in the 300 MiB gate.
5. Benchmark Syrian colloquial recognition, cabin-noise accuracy, TTS intelligibility, cold start, latency, peak RAM, and complete installed footprint on the actual head unit.
6. Only then proceed to authorized vehicle event and control integration without disturbing factory systems.
