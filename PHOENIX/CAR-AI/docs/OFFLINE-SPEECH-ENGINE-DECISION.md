# Offline speech engine decision — dialect-first evaluation

Updated: 2026-12-24

## Non-negotiable storage ceiling

The complete installed assistant must stay **at or below 1 GiB (1,073,741,824 bytes)**. This includes expanded APK contents, native runtime libraries, and all mandatory model, tokenizer, and front-end assets. CI rejects any plan or measured installation above this limit. Keep a safety margin of 128 MiB.

Use one selected ASR and one selected TTS model; optional alternatives are not all installed together. Do not select a model solely because it fits the former 300 MiB target, and never exceed 1 GiB.

## ASR candidate — retain for evaluation, not final selection

**Moonshine Base Arabic quantized (sherpa-onnx)**

- Published model repository reports approximately 142 MB total.
- Files include a 109 MB merged decoder, a 31.3 MB encoder, and a 549 kB token file.
- It is an Arabic candidate, not proof of Syrian dialect accuracy.
- Must be benchmarked against Syrian colloquial phrases and realistic cabin noise.

Source: https://huggingface.co/csukuangfj2/sherpa-onnx-moonshine-base-ar-quantized-2026-02-27

## TTS candidate — preferred first on-device dialect prototype

**tiny-voca-neural-levantine-code-switching**

- Model card identifies Syrian, Lebanese, Jordanian, and Palestinian Arabic support, with two voices.
- Neural acoustic/vocoder ONNX graph is reported as 27.5 MB; this is not the complete application footprint.
- The ONNX path uses a CATT front end and Levantine pronunciation rules.
- Model card reports about 120× real time on one CPU thread for the ONNX path.
- Training used synthetic speech; training data is not published.
- The dialect is a Levantine mix, not a guarantee of one specific Syrian city accent. Test the voice before selecting it.
- Review bundled eSpeak NG data license obligations before distribution.

Source: https://huggingface.co/oddadmix/tiny-voca-neural-levantine-code-switching

## Native runtime evaluation

**sherpa-onnx Android runtime — first ASR integration candidate**

- Official documentation confirms local/offline ASR and TTS support and Android Java/Kotlin APIs.
- The Android build guide documents separate ABI builds. It says to select only one ABI; arm64-v8a is the common choice, but the actual Changan head-unit ABI must be read before packaging.
- One documented arm64-v8a build reports approximately 15 MB for `libonnxruntime.so` and 3.7 MB for `libsherpa-onnx-jni.so`. These are reference figures, not a pinned release guarantee.
- Reserve 19 MB provisionally for the pair; replace this estimate with measured library bytes from the exact pinned release before selecting it.
- Do not package x86, x86_64, and ARM variants together.
- The official docs also show a large demo APK whose size is dominated by its sample model; do not use that demo APK size as the runtime-only estimate.

Sources:
- https://k2-fsa.github.io/sherpa/onnx/
- https://k2-fsa.github.io/sherpa/onnx/android/build-sherpa-onnx.html

Tiny-Voca's CATT/eSpeak front-end and model interface still need a reproducible Android integration test. Do not assume the sherpa-onnx API automatically supports this particular model graph.

## High-quality Syrian TTS research candidate — not suitable for current head-unit target

**Replica Harf SY**

- Explicit Syrian/Levantine specialization.
- Published total model size is approximately 3.22 GB and benchmark memory is high.
- Published license is non-commercial.
- Excluded because it alone exceeds the hard 1 GiB installation ceiling.

Source: https://huggingface.co/tokenaii/Replica-Harf-SY

## Runtime architecture

- Keep deterministic intent, dialogue, context, and safety core lightweight.
- Evaluate sherpa-onnx for ASR; evaluate a compatible ONNX Runtime path for Tiny-Voca TTS and its CATT front end.
- Do not add a native dependency until exact release, ABI, license, API, and APK build are verified.
- Keep model files outside Git history.
- Load ASR/TTS lazily and serialize inference on constrained head units.
- Use explicit press-to-talk activation for the prototype. No always-listening wake word yet.
- Low-confidence recognition must ask the driver to repeat; never guess a vehicle action.
- No cloud fallback.
- Preserve the factory voice assistant and steering-wheel behavior.
- Vehicle actions remain unavailable until official, documented, authorized vehicle APIs are identified and validated.

## Footprint accounting

CI reports expanded APK contents plus model/runtime reservations or actual downloaded files, with a 128 MiB safety reserve. The hard limit is 1 GiB. Exact model assets, native libraries, tokenizer/front-end data, and final APK must all be included. The current model/runtime figures are reservations only; actual complete assets must replace estimates before release.

## Required head-unit benchmark

Record Android version, ABI, RAM, CPU/chipset, available storage, and microphone routing. Then measure:
- cold and warm startup;
- recognition latency and real-time factor;
- peak RAM and CPU for ASR and TTS;
- Syrian colloquial word error rate in quiet and noisy cabin conditions;
- spoken intelligibility through the vehicle speakers;
- full installed footprint and thermal behavior.

No performance or dialect-accuracy claims are made until these tests run on the actual Changan X5 Plus head unit.

## Current status

The JS orchestration, conversation manager, Android shell, and lifecycle memory bridge exist. Native ASR/TTS adapters are **not yet integrated**. These candidates are evaluation choices, not a finished voice assistant.


## Commercial on-device candidate — Munsit Edge (not integrated)

CNTXT AI publicly announced Munsit Edge on 13 May 2026 as an on-device Arabic speech-to-text product with native SDKs for Android and other platforms, intended to run without a network connection. Its public announcement describes support for major dialect groups including Levantine, but does not publish a downloadable Android SDK, binary, API reference, supported ABI matrix, model footprint, or Android 9 compatibility statement. Those details must be confirmed from the vendor package before integration.

The current Munsit service terms describe on-premises deployment as subject to an Order Form and additional licensing terms. The terms also state that air-gapped/no-egress operation requires the Order Form to specify it and the vendor to provide an offline licensing/update mechanism. This means a generic cloud API key is not sufficient for this project's offline requirement, and the proprietary model must not be copied or bundled without an explicit license covering the target head unit and distribution model.

**Decision:** keep Munsit Edge as the preferred vendor evaluation path, but do not claim it is integrated or available. Integration is blocked until an authorized Android SDK package, technical documentation, written offline/no-egress entitlement, target-device compatibility, and exact asset/runtime sizes are supplied. Do not add microphone permission or enable press-to-talk until that package is integrated and tested. If authorized SDK access is not available, continue evaluating the open-source Moonshine Arabic + Tiny-Voca Levantine route as a separate fallback, with Syrian dialect accuracy and complete front-end licensing still unverified.

Vendor references:
- https://www.zawya.com/en/press-release/companies-news/cntxt-ai-introduces-munsit-edge-342883
- https://www.munsit.com/terms-and-conditions-munsit


## Important scope clarification — ASR vs TTS

Munsit Edge is publicly described as an on-device **speech-to-text (ASR)** product. The announcement does not establish that Munsit Edge itself includes an offline text-to-speech (TTS) SDK. CNTXT separately describes Faseeh as the TTS component of the broader Munsit voice platform, but public materials reviewed here do not establish that Faseeh has an on-device Android SDK, supports Android 9, or can be licensed for air-gapped use. Therefore the full voice loop needs two independently verified capabilities: local ASR and local TTS. Do not mark the speech pipeline complete based on ASR alone.

## Target head-unit compatibility gate

The current Android shell has minSdk 26, so Android 9 (API 28) is above the declared minimum. This does **not** prove compatibility with the vehicle head unit: vendor SDKs must explicitly support API 28 and the actual CPU ABI, and must pass on-device audio, latency, memory, and thermal tests. The device ABI and available RAM are still unknown. No microphone permission is declared at this stage.
