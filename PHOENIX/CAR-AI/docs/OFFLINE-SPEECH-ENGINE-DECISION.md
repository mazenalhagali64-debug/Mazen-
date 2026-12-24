# Offline speech engine decision — dialect-first evaluation

Updated: 2026-12-24

## Non-negotiable storage ceiling

The complete installed assistant must stay **at or below 1 GiB (1,073,741,824 bytes)**. This includes expanded APK contents, native runtime libraries, and all mandatory model, tokenizer, and front-end assets. CI rejects any plan or measured installation above this limit. Keep a safety margin.

Do not choose a poor model merely to stay under the old 300 MiB limit, but do not exceed 1 GiB. Use one selected ASR and one selected TTS model; optional alternatives are not all installed together.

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
- ONNX path does not require PyTorch. Its front end uses CATT and Levantine pronunciation rules.
- Model card reports about 120× real time on one CPU thread for the ONNX path.
- Training used synthetic speech; training data is not published.
- The dialect is Levantine mix, not a guarantee of one specific Syrian city accent. Test the voice before selecting it.
- Review bundled eSpeak NG data license obligations before distribution.

Source: https://huggingface.co/oddadmix/tiny-voca-neural-levantine-code-switching

## High-quality Syrian TTS research candidate — not suitable for current head-unit target

**Replica Harf SY**

- Explicit Syrian/Levantine specialization.
- Published total model size is approximately 3.22 GB and benchmark memory is high.
- Published license is non-commercial.
- Excluded because it alone exceeds the hard 1 GiB installation ceiling.

Source: https://huggingface.co/tokenaii/Replica-Harf-SY

## Runtime architecture

- Keep deterministic intent, dialogue, context, and safety core lightweight.
- Use sherpa-onnx as the first ASR runtime candidate; evaluate ONNX Runtime Android for Tiny-Voca TTS and its CATT front end.
- Do not add a native dependency until ABI packaging, license, API, and APK build are verified.
- Keep model files outside Git history.
- Load ASR/TTS lazily and serialize inference on constrained head units.
- Use explicit press-to-talk activation for the prototype. No always-listening wake word yet.
- Low-confidence recognition must ask the driver to repeat; never guess a vehicle action.
- No cloud fallback.
- Preserve the factory voice assistant and steering-wheel behavior.
- Vehicle actions remain unavailable until official, documented, authorized vehicle APIs are identified and validated.

## Footprint accounting

CI reports expanded APK contents plus the greater of planned candidate reservations or actual downloaded model bytes. The hard limit is 1 GiB. Exact model assets, native libraries, tokenizer/front-end data, and final APK must all be included. Keep a margin for updates and Android installation overhead.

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
