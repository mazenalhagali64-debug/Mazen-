# Offline speech engine decision — size-constrained shortlist

Updated: 2026-12-23

## Current engineering decision

Keep **sherpa-onnx** as the first Android runtime candidate, but do not add a native dependency or claim the speech engine works until the Android build, ABI, model API, and device benchmarks pass.

The complete installed footprint must stay strictly below **300 MiB**, including the expanded APK and all model files. The CI size audit now reserves space for the candidate models even before they are downloaded.

## ASR candidate

**Moonshine Base Arabic quantized (sherpa-onnx)**

- Published model repository reports approximately 142 MB total.
- Files include a 109 MB merged decoder, a 31.3 MB encoder, and a 549 kB token file.
- This is an Arabic candidate, not proof of Syrian dialect accuracy.
- Must be benchmarked against recorded Syrian colloquial phrases and realistic cabin noise.

Source: https://huggingface.co/csukuangfj2/sherpa-onnx-moonshine-base-ar-quantized-2026-02-27

## TTS candidate

**Nabra-82M Arabic INT4 for sherpa-onnx**

- Published model card reports 57 MB for the INT4 ONNX model, plus a small voice file and token vocabulary.
- The model card explicitly describes the voice as Modern Standard Arabic (MSA), not Syrian dialect.
- Use only as a compact baseline for pronunciation and latency tests; do not claim it meets the desired Syrian conversational voice.

Source: https://huggingface.co/marwanelamami/nabra-82m-sherpa-onnx

## Candidates not selected for the initial 300 MiB budget

**Supertonic 3 Arabic INT8** is listed at about 145 MB. Pairing it with the 142 MB Moonshine ASR candidate would reserve about 287 MB for model files alone, before Android runtime libraries and the application. It is therefore excluded from the initial combination unless a materially smaller ASR/TTS pair is proven.

Source: https://huggingface.co/csukuangfj2/sherpa-onnx-supertonic-3-tts-int8-2026-05-11

## Runtime integration constraints

- Restrict Android packaging to the actual head-unit ABI after it is measured; do not ship unused x86 or other ABI native libraries.
- Inspect the exact sherpa-onnx Android artifact contents and license before adding it.
- Do not bundle model binaries in Git history.
- Keep model downloads optional and separate from the APK; after models are installed, all recognition and synthesis must run offline.
- Do not include any cloud fallback.
- Load ASR/TTS only when needed and unload on memory pressure.
- Explicit user activation only for the prototype; no always-listening wake word yet.
- Low-confidence recognition must ask for repetition, never guess a vehicle action.
- Preserve the factory voice assistant and steering-wheel behavior.
- Vehicle actions remain unavailable until official, authorized vehicle APIs are identified and validated.

## Size accounting

CI enforces:
- Expanded APK contents (not just compressed APK file size).
- A reserved model footprint for the current candidate ASR and TTS assets.
- If actual model files are present in `android/app/build/runtime-models/`, their measured total replaces the planned reservation.
- Strict failure at 300 MiB or above.

The current candidate reservation is approximately 199 MB (142 MB ASR + 57 MB TTS). This is a planning estimate based on published rounded sizes, not a measured installed footprint. Native runtime libraries and the final APK are counted separately by CI.

## Required head-unit benchmark

Record Android version, ABI, RAM, CPU/chipset, available storage, and microphone routing. Then measure:
- cold and warm startup;
- recognition latency and real-time factor;
- peak RAM and CPU for ASR and TTS;
- Syrian colloquial word error rate in quiet and noisy cabin conditions;
- spoken intelligibility through the vehicle speakers;
- complete installed footprint.

No performance or dialect-accuracy claims are made until these tests run on the actual Changan X5 Plus head unit.

## Current status

The JS orchestration, conversation manager, Android shell, and lifecycle memory bridge exist. Native ASR/TTS adapters are **not yet integrated**. The model shortlist and CI reservations are evaluation scaffolding, not a finished voice assistant.
