# PHOENIX CAR AI

**An offline-first, Syrian-Arabic driver companion concept for the Changan X5 Plus Android head unit.**

PHOENIX CAR AI is designed around the driver's real needs, not a short list of memorized voice commands. The driver speaks naturally; the system normalizes dialect, identifies intent and entities, resolves conversational context, checks safety and vehicle capability, then produces a typed action proposal.

> Current milestone: product architecture + local intent-router prototype + test fixtures. The prototype is a **simulator only**. It does not send commands to a real vehicle.

## Product principles

1. **Driver-first:** think through the whole trip: before departure, while parked, during a journey, arrival, and after the trip.
2. **Meaning over exact phrases:** different Syrian expressions should map to the same intent.
3. **Context-aware:** "open the driver's window", followed by "a little more", should refer to the same window only when the context is unambiguous.
4. **Offline by default:** speech recognition, normalization, routing, phrase packs, and preferences should work locally after installation.
5. **Small and predictable:** deterministic rules handle common requests; an optional compact classifier may be evaluated later, never required for core operation.
6. **Capability-aware:** a feature is not advertised as controllable until it is verified on the exact head unit and vehicle trim.
7. **Safety before convenience:** uncertain requests are clarified; actions that could distract the driver or affect vehicle movement are blocked or restricted.
8. **Honest evidence:** simulated, unsupported, not-tested, and verified are separate states.

## Driver domains

- Cabin comfort: temperature, fan, air direction, recirculation, defog/defrost.
- Windows and roof: each window, all windows, sunroof/roof vent, partial positions only if the official interface exposes them.
- Lighting and visibility: cabin illumination, screen brightness, instrument illumination where supported, defog assistance.
- Media: volume, mute, playback, source, next/previous track.
- Navigation: destination, home/favourites, route status, remaining distance/time, nearby useful places when map data is available offline.
- Parking and awareness: display an existing camera view or parking information only through an approved interface; never invent sensor data.
- Vehicle information: fuel/range, tyre warnings, doors, service reminders, warning explanations, only when reliable read-only data is available.
- Trip assistance: planned stops, rest reminders, arrival summary, saved preferences.
- Voice interaction: repeat, cancel, correct, clarify, confirm, and multi-part requests.

## Architecture

```text
Microphone / steering-wheel voice key
        |
Offline ASR adapter (replaceable)
        |
Arabic/Syrian normalizer
        |
Phrase + entity + context resolver
        |
Intent router (rules first; optional tiny classifier later)
        |
Safety policy + capability registry
        |
Typed action proposal
        |
Simulator (current) / approved OEM adapter (future, disabled)
        |
Short spoken confirmation + local audit log
```

### Components

- `engine/src/normalizer.mjs`: Arabic text normalization.
- `engine/src/router.mjs`: deterministic intent extraction.
- `engine/catalog/intents.json`: intent families and capability status.
- `engine/tests/router.test.mjs`: offline test cases.
- `engine/tools/collect-device-info.sh`: read-only Android/ADB inventory helper.
- `docs/PRODUCT-VISION.md`: full product scope and driver journey.
- `docs/SAFETY-AND-BOUNDARIES.md`: safety and action policy.
- `docs/VEHICLE-DISCOVERY.md`: evidence checklist for the exact head unit.

## Run the prototype

Requires Node.js 20+; no npm packages and no network access are needed.

```sh
cd PHOENIX/CAR-AI/engine
node --test
node src/cli.mjs "افتح بلور الشوفير"
node src/cli.mjs "افتح البلور الوراني عاليمين"
node src/cli.mjs "بدي روح على حمص"
```

The CLI prints a JSON proposal only. It never controls the car.

## Offline speech recognition direction

ASR is a pluggable interface. First benchmark Android's available on-device speech services and small offline engines against recorded, consented Syrian-Arabic samples. Do not assume that Android's default recognizer is offline. Select an engine only after measuring Arabic dialect accuracy, cold-start time, RAM, CPU, APK size, and licensing on the actual head unit.

## Delivery stages

1. **Foundation:** this specification, deterministic parser, catalogue, tests, and device inventory.
2. **Dialect coverage:** build a consented phrase corpus, add variants and ambiguity tests.
3. **ASR benchmark:** compare offline candidates on the target hardware.
4. **Vehicle capability audit:** identify the exact model year, trim, Android build, supported official APIs, and current assistant package.
5. **Android shell:** microphone UX, offline assets, preferences, logs, and voice feedback.
6. **Approved integration:** only documented, authorized interfaces; no guessed broadcasts or safety bypasses.
7. **Road-readiness review:** independent review, parked-only validation, failure-mode testing, and owner approval.

## Status vocabulary

- `simulated`: parser output only.
- `unknown`: vehicle support has not been established.
- `read_only_verified`: reliable data retrieval confirmed.
- `control_verified`: an approved OEM interface has been validated under safe test conditions.
- `blocked`: policy forbids the action in the current state.
- `not_tested`: no evidence has been collected.

Do not change a capability to `control_verified` based on a guessed package name, reverse-engineered symbol, or successful JSON parse.
