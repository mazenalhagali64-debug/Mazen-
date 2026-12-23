# PHOENIX CAR AI — Status

Updated: 2026-12-23

## Current milestone

Foundation committed on branch car-ai/offline-foundation-v1.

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

Not implemented:
- Offline speech-to-text.
- Offline Arabic text-to-speech engine.
- Android microphone and steering-wheel-key application.
- Trusted vehicle door event integration.
- Real navigation handoff or vehicle control.
- Vehicle capability verification.

## Test evidence

An initial Actions run reported 18 of 19 tests passing. The failed Syrian mute phrase was corrected in a later commit, but a passing rerun has not been observed. Do not claim tests are green.

## Next steps

1. Obtain a fresh passing Actions run.
2. Expand dialect and ambiguity tests.
3. Benchmark offline Arabic ASR and TTS on the actual head unit.
4. Identify documented, authorized vehicle events and interfaces.
5. Build the Android voice shell while preserving the factory assistant.
