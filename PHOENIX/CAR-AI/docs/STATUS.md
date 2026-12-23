# PHOENIX CAR AI — Status

Updated: 2026-12-23

## Current milestone

Foundation committed on branch `car-ai/offline-foundation-v1`.

Implemented:
- Product vision and driver-domain map.
- Safety and integration boundaries.
- Read-only Android head-unit inventory helper.
- Arabic/Syrian phrase normalizer.
- Deterministic intent router prototype.
- Intent/capability catalogue.
- Node built-in test suite.
- GitHub Actions workflow for catalogue validation, tests, and syntax checks.

Not implemented yet:
- Offline speech-to-text engine.
- Android microphone/voice-key application.
- Multi-intent conversation planner.
- Persistent context and preference store.
- Real navigation app handoff.
- Any real vehicle adapter or control.
- Vehicle-specific capability verification.

## Verification record

- GitHub Actions run for commit `631f2a8df978b30280ce9ecf22d283a2b4f7ac59`: 18 tests passed, 1 failed.
- The failing case was the Syrian phrase `سكّت الموسيقى`; the normalizer removed the shadda while the phrase matcher expected a different spelling.
- A fix was committed in `d5f2db4915543c676546850d83db81ecccae3ada`.
- A subsequent documentation commit is `210b64b9e8bb6f635cfabaf69432e6e65aea8653`.
- A passing rerun for the corrected commit has **not** been observed. Do not mark the test suite as passing yet.
- Node syntax-check step was skipped in the failed run because the test step failed first.
- No Claude review has been received. The review packet is prepared separately; creating it is not evidence of review.

## Next engineering steps

1. Obtain a fresh Actions run for the current branch head and record the actual result.
2. Expand dialect phrase tests and add ambiguity/false-activation cases.
3. Add structured multi-intent parsing and explicit negation/exceptions.
4. Benchmark offline ASR on the actual head unit.
5. Collect read-only head-unit details and official capability documentation.
6. Keep any future integration disabled until an authorized OEM interface and safety validation exist.
