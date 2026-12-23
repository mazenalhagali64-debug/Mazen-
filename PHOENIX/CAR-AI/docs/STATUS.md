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
- Size-aware Arabic ASR/TTS candidate shortlist: Moonshine Arabic quantized (~142 MB) + Nabra INT4 Arabic MSA (~57 MB) reserved as evaluation candidates; neither is integrated or validated for Syrian dialect.
- Lazy-load runtime governor with one-inference-at-a-time policy, memory trimming, sleep/unload lifecycle, and tests.
- CI APK build verified on the Android shell baseline: debug APK compressed size 814,361 bytes (0.78 MiB). The earlier compressed-APK-only check passed; the newer expanded-APK plus reserved-model budget audit is pending.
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

- GitHub Actions run **51399698830** completed with conclusion **success** for the Android shell baseline. `gradle assembleDebug` completed successfully and produced `app-debug.apk` at **814,361 bytes (0.78 MiB compressed)**. The compressed-APK-only check passed. This does not measure expanded installed footprint or include future model assets.
- GitHub Actions run **51399034042** completed with conclusion **success** for commit `4e21a6c02e68ad5c3b297a57470808940e59c20f`; it ran the Node suite including runtime-governor tests and syntax checks.
- A newer CI size audit now measures expanded APK contents and reserves the planned ASR/TTS model footprint. Its result is pending; do not treat the 300 MiB target as verified yet.

## Resource policy

- Hard installed-size limit: less than 300 MiB including mandatory model assets.
- Keep the deterministic core lightweight; no always-running general-purpose LLM.
- Load ASR and TTS only on demand.
- Run one inference task at a time.
- Unload TTS first, then ASR, on memory pressure or sleep.
- Do not claim RAM or latency figures until measured on the actual head unit.

## Next steps

1. Confirm the latest expanded-APK plus model-reservation CI audit.
2. Verify sherpa-onnx Android ABI/API and native artifact contents before adding any runtime dependency.
3. Benchmark the candidate Arabic TTS voice and ASR model for Syrian colloquial quality before selecting production assets.
4. Connect native ASR/TTS adapters behind the tested contracts without exceeding the complete installed-size budget.
4. Measure the complete installed footprint and peak runtime RAM on the actual head unit.
5. Benchmark Syrian Arabic accuracy, cold start, and response latency.
6. Verify documented, authorized vehicle events without disturbing factory systems.


## Latest size-audit correction (2026-12-23)

A review of the first expanded-APK audit found that the ZIP listing timestamp parser did not match the runner's timestamp format, so it reported zero expanded APK bytes. That result was not accepted as a valid size measurement. The parser has been corrected and the audit now fails closed if expanded APK contents cannot be measured. A fresh CI run is queued for the corrected implementation; the 300 MiB expanded-footprint check is not yet confirmed.


## Device compatibility diagnostics and APK artifact (2026-12-23)

- Added `android/app/src/main/java/ai/phoenix/car/DeviceProfile.kt`: a local, read-only snapshot of Android API/version, supported ABIs, total RAM, hardware and SoC model where available.
- Added a **فحص توافق الجهاز** action to the prototype screen. It does not request microphone, location, network, serial-number, or account permissions and does not transmit the profile.
- Updated the Android README with the diagnostic scope and privacy limits.
- Updated CI to upload the debug APK as a 7-day artifact only after the APK size gate passes.
- The latest engine tests passed. Android build, expanded APK measurement, and artifact upload are still running; no successful artifact or final 300 MiB acceptance is claimed yet.
