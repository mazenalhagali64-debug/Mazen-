# Vendor SDK request — PHOENIX CAR AI

Status: request specification only; no vendor package has been received or licensed.

## Product scope requested from CNTXT AI

We need an offline, on-device speech stack for a Changan X5 Plus center display. Please confirm separately:

1. **Munsit Edge ASR SDK**
   - Android AAR/SDK and JNI/native libraries, with source-level integration example.
   - Arabic dialect coverage including Syrian/Levantine colloquial speech; provide a representative Syrian evaluation set and measured WER.
   - Fully offline inference after installation, with no telemetry/network calls required at runtime.
   - Written permission for air-gapped use, redistribution/installation on a privately owned vehicle head unit, and offline license activation/update.
2. **TTS SDK**
   - Confirm whether Faseeh has a separate on-device Android TTS SDK.
   - Confirm Syrian/Levantine voice availability and whether the voice is licensed for this use.
   - Confirm no cloud dependency for synthesis.
3. **Android/device compatibility**
   - Android 9 / API 28 support (not merely modern Android).
   - Supported ABIs: arm64-v8a and/or armeabi-v7a; identify the exact required ABI.
   - Minimum Android RAM, peak RAM during inference, CPU requirements, thermal behavior, and recommended audio sample rate/channel format.
   - Tested Android audio capture/playback path and lifecycle behavior for a foreground, press-to-talk interface.
4. **Footprint and performance**
   - Exact installed sizes for SDK, native runtime, model, tokenizer/front-end, voice assets, and license components.
   - Peak working memory, cold-start time, first-token/first-audio latency, real-time factor, and sustained thermal test results.
   - Confirmation that the complete installed footprint can fit within our strict 1 GiB ceiling, including 128 MiB safety reserve.
5. **Commercial/legal**
   - Evaluation license and production license terms, pricing, deployment restrictions, support policy, and whether a personal non-commercial evaluation is permitted.
   - Written confirmation that no audio leaves the device and no network connection is needed during normal operation.

## Integration acceptance criteria

- Receive an authorized SDK package and written license before adding binaries.
- Verify checksums and vendor documentation; do not commit secrets or license keys.
- Build a small Android 9 sample app first; no vehicle controls or OEM-system changes.
- Test Syrian speech in a quiet cabin and with road/cabin noise using consented sample recordings.
- Test offline mode with network disabled.
- Measure expanded APK + all model/runtime assets + 128 MiB reserve; hard fail above 1 GiB.
- Test CPU/RAM/thermal performance and repeated press-to-talk sessions.
- Keep microphone permission disabled until the authorized local ASR SDK is integrated and the user explicitly approves microphone use.
- Keep vehicle-control APIs out of scope until official, documented, safe OEM interfaces are available.

## Current decision

Munsit Edge is a credible vendor candidate for local ASR, but public materials alone are not an SDK. TTS must be verified separately; do not assume Munsit Edge includes offline Faseeh TTS. Until the vendor supplies the requested package and answers, the current app remains a visual shell with a decorative animated orb.
