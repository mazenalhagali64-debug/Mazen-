# Product Vision — Think Like the Driver

## The promise

The driver should not need to memorize command syntax. They should be able to speak naturally in Syrian Arabic, use short phrases, correct themselves, and refer to something mentioned a moment ago. PHOENIX CAR AI should understand the driver's goal, not pretend every phrase is a valid vehicle command.

The scope is a practical vehicle companion, not a general chatbot.

## 1. Before departure

- Prepare the cabin: temperature, fan, air direction, recirculation, and defogging where supported.
- Open navigation and select a destination or saved place.
- Read available vehicle information: fuel/range, warnings, tyre alerts, doors, and service reminders.
- Set media volume and source.
- Adjust display brightness and cabin lighting where supported.
- Recall a saved comfort profile.
- Explain a dashboard warning in short, plain Arabic using the actual warning text or code.

## 2. Cabin comfort

### Climate
- Warmer / cooler / exact temperature when the interface exposes it.
- Fan faster/slower/off.
- Air toward face, feet, or windshield.
- Recirculation on/off.
- Defog or defrost.
- "I'm cold", "it's stuffy", "air is hitting my face", "my feet are cold", "the windshield is fogging".
- Resolve pronouns such as "make it warmer" only if the previous target is clear.

### Windows and roof
- Driver, front passenger, rear-left, rear-right, all windows.
- Open, close, and partial position only if the official system supports it.
- Sunroof/roof vent open, close, tilt, or slide only if supported.
- Natural references: "my window", "the one behind me on the right", "the passenger side", "all of them".
- Exclusions: never infer a window target from "over there"; ask which one.

### Lighting and visibility
- Cabin lights and supported ambient-light settings.
- Screen brightness and night mode.
- Defog/defrost.
- Exterior lights are treated as safety-critical: no arbitrary automation or hidden control.

## 3. Media and sound

- Volume up/down by a small amount or a stated number.
- Mute/unmute.
- Play/pause, next/previous, repeat.
- Radio/source selection when available.
- "It's too loud", "I can't hear", "go back to the previous song".
- Keep confirmation short and do not read long lists while the vehicle is moving.

## 4. Navigation and places

- Set a destination from a spoken place name.
- Home, saved places, recent destinations.
- Ask for remaining distance or estimated arrival when map data is available.
- Request an alternate route or avoid a road type if the installed navigation app supports it.
- Find fuel, parking, food, repair, or medical services only when a map/search dataset is available.
- "Take me home", "how much is left?", "are we close?", "I missed the turn".
- If a destination name is ambiguous, ask which city/place. Never invent a destination.

## 5. Parking and low-speed awareness

- Open an existing camera display only through the vehicle's approved interface and only under its normal operating conditions.
- Explain displayed parking warnings if actual data is available.
- No autonomous steering, braking, acceleration, gear selection, or parking manoeuvres.
- No fake camera/sensor data and no bypassing factory interlocks.

## 6. Vehicle information and ownership

- Read-only status: range, fuel, tyre pressure warnings, doors, lights, battery/charging information if exposed.
- Service reminders and maintenance schedule notes.
- Explain a warning using exact data; if it is safety-critical, advise stopping safely and consulting the vehicle manual or qualified service.
- Store owner preferences locally and allow review, export, and deletion.

## 7. Trip companion

- Departure checklist while parked.
- Arrival reminder and saved destination.
- Optional rest-stop reminder on long journeys.
- Short arrival summary.
- No nagging, unnecessary notifications, or complex interaction while moving.

## 8. Conversation intelligence

### Synonyms and dialect
The same intent may be expressed in many ways. Examples:
- "افتح بلور الشوفير", "نزل قزازي", "افتح شباكي" → possible driver-window request.
- "بردان", "الدنيا برد", "دفيني" → possible heating request.
- "شوبان", "حران", "الجو نار" → possible cooling request.
- "وديني عحمص", "بدي روح على حمص", "خذني على حمص" → navigation destination request.

These are seed examples, not a closed command list. Grow coverage from real, consented test phrases and measure false positives.

### Context
- "افتح بلور الشوفير" → identify driver window.
- "نزّله شوي" → resolve "it" to the last window only if the conversation state is fresh and unambiguous.
- "لا، قصدي اليمين" → replace the target before any action proposal is accepted.
- "وقف" or "إلغاء" → cancel the pending proposal.
- "كلهم إلا الشوفير" → represent inclusion and exclusion explicitly; never silently drop an exception.

### Multi-intent requests
Split a sentence into ordered proposals, validate each independently, and report which were understood. One unsafe or ambiguous part must not cause unrelated actions to execute.

### Confidence and clarification
- High confidence + known capability: prepare a proposal.
- Medium confidence: ask a short clarification.
- Low confidence: say it did not understand.
- Similar-sounding commands with different consequences must never be auto-selected.

## 9. Personalization and privacy

- Local-only preferences by default.
- No cloud speech processing in offline mode.
- No background microphone recording.
- Clear microphone-active indicator.
- No collection of location history unless the owner explicitly enables a local feature.
- Export/delete controls for preferences and logs.
- Avoid storing raw audio; if evaluation recordings are used, obtain consent and provide deletion.

## 10. Success metrics

- Intent accuracy by category and dialect phrase set.
- Entity accuracy: seat/side/window/temperature/destination.
- False activation rate (especially safety-sensitive intents).
- Clarification rate and successful correction rate.
- ASR word error rate on Syrian Arabic samples.
- Cold-start latency, inference latency, CPU, RAM, storage, and thermal impact.
- Offline completeness: no hidden network dependency for core functions.
- Zero unapproved physical actions in simulator and test suite.
