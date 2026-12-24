# Offline speech engine decision — dialect-first evaluation

Updated: 2026-12-24

## Decision after relaxing the 300 MiB limit

The former 300 MiB ceiling is no longer a hard requirement. Do not select a weak model solely to fit that number. The current planning target is around 1 GiB for the complete installed assistant, but it is advisory until the actual Changan X5 Plus head-unit profile is measured. A larger package is acceptable only when its quality benefit is demonstrated and the head unit has enough storage and RAM.

Storage size and runtime RAM are separate constraints. The head unit's CPU, ABI, RAM, thermal behavior, and microphone routing must be measured before choosing the final ASR model or loading policy.

## ASR candidate — retain for evaluation, not final selection

**Moonshine Base Arabic quantized (sherpa-onnx)**

- Published model repository reports approximately 142 MB total.
- Files include a 109 MB merged decoder, a 31.3 MB encoder, and a 549 kB token file.
- It is an Arabic candidate, not proof of Syrian dialect accuracy.
- Must be benchmarked against Syrian colloquial phrases and realistic cabin noise.
- Keep a Whisper-family Arabic-dialectal candidate in the comparison if it can be exported to a supported mobile runtime with a practical memory footprint.

Source: https://huggingface.co/csukuangfj2/sherpa-onnx-moonshine-base-ar-quantized-2026-02-27

## TTS candidate — preferred first on-device dialect prototype

**tiny-voca-neural-levantine-code-switching**

- The model card identifies Syrian, Lebanese, Jordanian, and Palestinian Arabic support, with two voices.
- The complete neural acoustic/vocoder ONNX graph is reported as 27.5 MB; this is not the complete application footprint.
- The ONNX path does not require PyTorch. Its front end uses CATT and Levantine pronunciation rules.
- The model card reports about 120× real time on one CPU thread for the ONNX path.
- Its training used 73 hours of synthetic speech; training data is not published.
- The dialect is Levantine mix, not a guarantee of a single Syrian city accent. Rare words may be mis-vowelled, and pauses may be longer than natural speech.
- Apache-2.0 applies to the model/code; bundled eSpeak NG data is GPL-3.0. Avoid bundling that data unless its use and distribution obligations are reviewed.
- Test both lv_male and lv_female voices with natural Syrian driving phrases before selecting a default.

Source: https://huggingface.co/oddadmix/tiny-voca-neural-levantine-code-switching

## High-quality Syrian TTS research candidate — not suitable for current head-unit target

**Replica Harf SY**

- Explicit Syrian/Levantine specialization.
- Published total model size is approximately 3.22 GB.
- Published benchmark hardware reports 3.60 GiB peak process RAM and recommends 8 GiB RAM.
- The published license is non-commercial.
- Do not integrate into the car app unless device resources, license, and a genuinely useful quality advantage are independently established.

Source: https://huggingface.co/tokenaii/Replica-Harf-SY

## Runtime architecture

- Keep the deterministic intent, dialogue, context, and safety core lightweight.
- Use sherpa-onnx as the first ASR runtime candidate; evaluate ONNX Runtime Android for the standalone Tiny-Voca TTS graph and its CATT front end.
- Do not add a native dependency until ABI packaging, license, API, and APK build are verified.
- Keep ASR and TTS model files outside Git history.
- Load ASR/TTS lazily and serialize inference on constrained head units.
- Use explicit press-to-talk activation for the prototype. No always-listening wake word yet.
- Low-confidence recognition must ask the driver to repeat; never guess a vehicle action.
- No cloud fallback.
- Preserve the factory voice assistant and steering-wheel behavior.
- Vehicle actions remain unavailable until official, documented, authorized vehicle APIs are identified and validated.

## Footprint accounting

CI reports:
- Expanded APK contents, not only compressed APK size.
- Reserved candidate model footprint.
- Actual downloaded model bytes when present in android/app/build/runtime-models/.
- A provisional 1 GiB planning target. Exceeding it is a warning, not an automatic failure, until the head unit is measured.

The model reservation is a planning estimate based on published sizes. It is not a measured installed footprint. Native runtime libraries, tokenizer/front-end assets, and the final APK must be counted separately.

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

The JS orchestration, conversation manager, Android shell, and lifecycle memory bridge exist. Native ASR/TTS adapters are **not yet integrated**. The candidates above are evaluation choices, not a finished voice assistant.
