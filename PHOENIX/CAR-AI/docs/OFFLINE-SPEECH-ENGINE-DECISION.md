# Offline speech engine decision — evaluation baseline

Updated: 2026-12-23

## Decision

Use **sherpa-onnx as the first Android integration candidate**, not as a claim that the vehicle head unit has already been tested. It supports Android/arm64 and provides local ASR and TTS APIs. Keep the engine behind small adapters so models can be replaced without changing the conversation/router.

### Speech recognition (ASR)

Primary candidate: `sherpa-onnx-moonshine-base-ar-quantized-2026-02-27`.

Reasons:
- The sherpa-onnx documentation lists this Arabic Moonshine v2 model and explicitly documents Android streaming microphone recognition.
- The model is quantized, making it a sensible first benchmark for a constrained head unit.
- The docs list Arabic as a supported Moonshine v2 language.

Important limitation: Arabic support does **not** prove reliable Syrian colloquial recognition. Benchmark real Syrian phrases, car cabin noise, road noise, music, and different microphone positions before selecting it for production. Keep whisper.cpp multilingual as a comparison candidate if Moonshine's dialect accuracy is insufficient; whisper.cpp documents Android support and recommends tiny/base models for Android, but actual Arabic accuracy and latency still need measurement.

### Speech synthesis (TTS)

Two Arabic candidates are worth listening to:
1. `vits-piper-ar_JO-SA_dii-high`: documented Arabic VITS/Piper voice with Android engine packages and Kotlin/Java examples. Its Jordanian/Arabic voice is a nearby dialect candidate, not a Syrian voice guarantee.
2. `supertonic-3-ar`: documented Arabic option in Supertonic 3, 10 speaker IDs, int8 model package, and Android engine packages. Evaluate naturalness, pronunciation, startup time, memory, and whether any speaker sounds suitable for Syrian conversational phrases.

Do not pick a production voice by model name alone. Play the same Syrian welcome and driving phrases through both candidates on the actual unit. Confirm model and voice licenses before redistribution.

## Runtime architecture

`microphone PCM -> local ASR adapter -> normalizer/router + conversation manager -> local TTS adapter -> Android audio output`

- No network calls, cloud APIs, or remote fallback in the speech path.
- Model files are separate downloadable assets; first-time model installation may require a connection, but recognition and synthesis after installation must work offline.
- Do not bundle large model binaries into Git history.
- Keep microphone activation explicit for the prototype; no always-listening wake word until battery, privacy, and false-trigger behavior are measured.
- If ASR confidence is low, ask the driver to repeat; never guess a vehicle action.
- Spoken responses for vehicle intents remain proposals until an official, authorized capability is verified.
- Keep factory voice assistant and steering-wheel behavior intact.

## Required head-unit benchmark before choosing a winner

Record and test:
- Android version, ABI (arm64-v8a or armeabi-v7a), RAM, free storage, CPU/chipset, microphone routing.
- Cold start and warm start time.
- Real-time factor / response latency on 2–5 second utterances.
- Peak memory and CPU while ASR and TTS run.
- Accuracy on a held-out Syrian phrase set in quiet cabin and with music/road noise.
- TTS intelligibility at normal car-speaker volume.

No performance figures are asserted until measured on the actual Changan X5 Plus head unit.

## Sources

- sherpa-onnx Android and offline capabilities: https://github.com/k2-fsa/sherpa-onnx and https://k2-fsa.github.io/sherpa/onnx/
- Arabic Moonshine v2 model and Android streaming example: https://k2-fsa.github.io/sherpa/onnx/
- Arabic TTS model catalogue: https://k2-fsa.github.io/sherpa/onnx/tts/all/Arabic/
- Piper Arabic Jordanian voice details and Android/Kotlin examples: https://k2-fsa.github.io/sherpa/onnx/tts/all/Arabic/vits-piper-ar_JO-SA_dii-high.html
- Supertonic 3 Arabic model details and Android packages: https://k2-fsa.github.io/sherpa/onnx/tts/all/Arabic/supertonic-3-ar.html
- whisper.cpp Android support: https://github.com/ggml-org/whisper.cpp/tree/master/examples/whisper.android

## Current status

This is an evidence-based evaluation shortlist and adapter contract, not a completed Android microphone/TTS integration. The target head unit specifications and real-world dialect benchmarks are still required.
