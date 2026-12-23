# Safety and Integration Boundaries

## Current implementation boundary

The current code is a local parser and simulator. It emits structured proposals for testing. It does **not** connect to vehicle controls, send Android broadcasts, invoke hidden services, manipulate windows/roof/climate, or interact with steering, brakes, accelerator, transmission, airbags, locks, or other safety systems.

This boundary is intentional. Real vehicle integration must not be improvised from guessed package names or undocumented commands.

## Driver attention

- Do not require typing, reading paragraphs, or navigating menus while driving.
- Keep voice responses brief.
- Defer nonessential setup, preference editing, and diagnostics until parked.
- Avoid repeated prompts or conversational loops.
- If the system cannot safely resolve an utterance, defer it rather than distract the driver.

## Action classes

| Class | Examples | Policy |
|---|---|---|
| Informational | Read verified range, explain a warning, remaining route | Read-only data only; clearly state when unavailable |
| Comfort proposal | Climate, cabin lights, media volume | Simulator now; future control only if approved and validated |
| Movable-body proposal | Windows, sunroof | No live actuation in this prototype; future operation only through approved OEM controls and factory interlocks |
| Navigation proposal | Destination, route preference | Emit a destination proposal; no route manipulation until the navigation app/API is verified |
| Safety-critical | Steering, braking, acceleration, gear, airbags, immobilizer, exterior safety lights | Out of scope; never implement control |
| Emergency | Contact emergency services | Must not be presented as a substitute for local emergency procedures or safe stopping |

## Mandatory guards for any future approved adapter

1. Capability must be explicitly registered for the exact head-unit software and vehicle trim.
2. The interface must be documented and authorized by the manufacturer or vehicle integrator.
3. Factory interlocks and permission checks must remain intact.
4. No command may be sent if the target is ambiguous, confidence is low, the vehicle state is unknown, or the system reports an error.
5. Actions affecting movable vehicle parts must respect factory restrictions and require parked-state validation where applicable.
6. No hidden broadcast guessing, privilege escalation, signature spoofing, accessibility abuse, or interlock bypass.
7. Every proposal must have a timeout, cancellation path, and audit event.
8. A failure must leave the original vehicle assistant and factory controls untouched.
9. Never replace or disable the original assistant as part of initial testing.
10. Validate with a qualified adult/technician and the vehicle manufacturer’s documentation before any real-vehicle connection.

## Confirmation policy

- No confirmation needed for local parsing or showing a read-only result.
- Clarify any missing target, side, amount, destination, or conflicting phrase.
- For any future vehicle operation, follow the OEM interface's confirmation and interlock rules; this project must not weaken them.
- "Cancel", "stop", "لا", and self-corrections invalidate the pending proposal.

## Privacy and security

- No credentials, session cookies, or personal account tokens in the repository.
- No raw audio by default.
- Local logs should store intent metadata, not unnecessary personal speech.
- ADB inventory output may include device identifiers; review and redact before publishing.
- Do not upload proprietary APKs, firmware, private keys, or personal data to a public repository.

## Release gate

A release cannot be called vehicle-ready until:
- Exact vehicle/head-unit identity is documented.
- Supported official interfaces are documented.
- Capability matrix is evidence-backed.
- Offline ASR is benchmarked on target hardware.
- False activations and ambiguity cases are tested.
- Factory assistant rollback is documented.
- Independent review and qualified safety validation are recorded.
