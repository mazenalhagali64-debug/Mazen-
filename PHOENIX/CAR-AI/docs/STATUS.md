# PHOENIX CAR AI — Status

Updated: 2026-12-23

## Current milestone

Foundation committed on branch `car-ai/offline-foundation-v1`.

Implemented:
- Product vision and driver-domain map.
- Safety boundaries and read-only Android inventory helper.
- Arabic/Syrian phrase normalizer and deterministic intent router prototype.
- Intent/capability catalogue and Node tests.
- GitHub Actions workflow.
- Voice personality and welcome specification.
- Local greeting policy module and tests.
- Local Syrian Arabic conversation manager with spoken replies, clarification, cancellation, and navigation confirmation proposals.
- Conversation response tests.
- Offline speech pipeline adapter contract and tests (native ASR/TTS engines not yet integrated).
- Evidence-based Arabic ASR/TTS evaluation shortlist and head-unit benchmark plan.
- Lazy-load runtime governor with one-inference-at-a-time policy, memory trimming, sleep/unload lifecycle, and tests.
- APK artifact size audit in CI, enforcing a strict under-300-MiB limit for generated APK outputs (this is not yet a full installed-footprint/model-assets audit).
- Minimal native Android host shell with a concrete lifecycle memory bridge, lazy-runtime controller contract, and foreground/background/memory-pressure callbacks.
- Android shell CI build job; production microphone, ASR/TTS, and vehicle integration remain excluded.

Not implemented:
- Offline speech-to-text production adapter.
- Offline Arabic text-to-speech production adapter.
- Android microphone and steering-wheel-key application.
- Native ASR/TTS runtime implementation behind the lifecycle controller contract.
- Trusted vehicle door event integration.
- Real navigation handoff or vehicle control.
- Vehicle capability verification.
- Release APK and measured installed-size / RAM benchmarks.

## Test evidence

GitHub Actions run **51399034042** completed with conclusion **success** for commit `4e21a6c02e68ad5c3b297a57470808940e59c20f`. It ran the full Node test suite, including the new runtime-governor tests, and completed syntax checks successfully. The subsequent workflow/status documentation commits triggered additional runs that were queued at the time of this update.

## Resource policy

- Hard installed-size limit: less than 300 MiB including mandatory model assets.
- Keep the deterministic core lightweight; no always-running general-purpose LLM.
- Load ASR and TTS only on demand.
- Run one inference task at a time.
- Unload TTS first, then ASR, on memory pressure or sleep.
- Do not claim RAM or latency figures until measured on the actual head unit.

## Next steps

1. Confirm the Android debug APK build and CI size audit.
2. Verify sherpa-onnx Android ABI/API and exact model package sizes before adding any runtime dependency.
3. Connect native ASR/TTS adapters behind the tested contracts without exceeding the complete installed-size budget.
4. Measure the complete installed footprint and peak runtime RAM on the actual head unit.
5. Benchmark Syrian Arabic accuracy, cold start, and response latency.
6. Verify documented, authorized vehicle events without disturbing factory systems.
