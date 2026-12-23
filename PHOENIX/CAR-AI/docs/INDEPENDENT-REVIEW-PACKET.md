# Independent Review Packet — PHOENIX CAR AI

## Review status

**Review requested / not yet received.** This document is a portable review brief. It is not proof that Claude or another reviewer has inspected the repository.

## Goal

Review the first PHOENIX CAR AI foundation for a lightweight, offline-first, Syrian-Arabic driver companion intended for a Changan X5 Plus Android head unit.

## Scope of this review

- Product vision and driver needs.
- Arabic normalizer and deterministic intent router.
- Intent catalogue and capability-state model.
- Safety boundaries and read-only device discovery.
- Unit-test coverage and GitHub Actions workflow.
- Architecture for future offline ASR and approved OEM integration.

## Files to inspect

- `README.md`
- `docs/PRODUCT-VISION.md`
- `docs/SAFETY-AND-BOUNDARIES.md`
- `docs/VEHICLE-DISCOVERY.md`
- `docs/STATUS.md`
- `engine/src/normalizer.mjs`
- `engine/src/router.mjs`
- `engine/catalog/intents.json`
- `engine/tests/router.test.mjs`
- `.github/workflows/car-ai-tests.yml`

## Questions for the reviewer

1. Find incorrect intent matches, missed Syrian expressions, normalization bugs, and target-resolution errors.
2. Identify cases where negation, correction, pronouns, dialect spelling, or ASR transcription errors could produce the wrong proposal.
3. Assess whether the confidence values are misleading or should be calibrated from a dataset.
4. Review whether the catalogue accurately separates planned intents from implemented behavior.
5. Review the safety boundaries for distraction, movable vehicle parts, navigation, privacy, and OEM interlocks.
6. Identify resource risks for a low-RAM Android head unit.
7. Recommend an offline ASR evaluation plan that does not assume dialect support without evidence.
8. Propose additional tests with expected JSON results.
9. Classify findings as critical/high/medium/low and cite exact file paths and lines.
10. State clearly which claims cannot be verified without the exact head unit and manufacturer documentation.

## Known verification issue

An initial Actions run reported 18/19 tests passing. The one failure was the phrase `سكّت الموسيقى`. A spelling-normalization fix was committed afterwards, but a passing rerun has not yet been observed. Please do not treat the test suite as green.

## Non-negotiable constraints

- No live vehicle-control implementation in this prototype.
- No guessed broadcasts, hidden privileged services, signature bypass, accessibility abuse, or factory-interlock bypass.
- No steering, braking, acceleration, transmission, airbag, immobilizer, or other safety-critical control.
- Keep the factory assistant and rollback path intact.
- Do not claim a test or review passed without direct evidence.

## Expected response

Return:
- Overall assessment.
- Findings by severity with file/line references.
- Missing tests and concrete test cases.
- Architecture improvements.
- Safety/privacy concerns.
- A prioritized repair plan.
- Explicit statement of what you did not run or could not verify.
