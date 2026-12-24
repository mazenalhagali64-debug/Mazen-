const DEFAULT_LOW_CONFIDENCE = 0.45;

function requireLocalAdapter(adapter, name, method) {
  if (!adapter || adapter.offline !== true || typeof adapter[method] !== "function") {
    throw new TypeError(`${name} must provide ${method}() and explicitly declare offline: true`);
  }
}

export function createSpeechPipeline({
  recognizer,
  conversationManager,
  synthesizer,
  playAudio = async () => {},
  minimumConfidence = DEFAULT_LOW_CONFIDENCE
} = {}) {
  requireLocalAdapter(recognizer, "recognizer", "transcribe");
  requireLocalAdapter(synthesizer, "synthesizer", "synthesize");
  if (!conversationManager || typeof conversationManager.handle !== "function") {
    throw new TypeError("conversationManager must provide handle()");
  }
  if (typeof playAudio !== "function") {
    throw new TypeError("playAudio must be a function");
  }

  let busy = false;

  return {
    get busy() {
      return busy;
    },

    async processAudio(audio, context = {}) {
      if (busy) return { ok: false, reason: "busy" };
      if (audio == null) return { ok: false, reason: "empty_audio" };

      busy = true;
      try {
        const recognition = await recognizer.transcribe(audio);
        const transcript = String(recognition?.text ?? "").trim();
        const confidence = Number(recognition?.confidence ?? 0);

        if (!transcript || !Number.isFinite(confidence) || confidence < minimumConfidence) {
          return {
            ok: false,
            reason: "low_confidence",
            transcript,
            confidence,
            prompt: "ما سمعتك منيح، فيك تعيد طلبك؟"
          };
        }

        const response = await conversationManager.handle(transcript, context);
        const audioResponse = await synthesizer.synthesize(response.text);
        await playAudio(audioResponse);

        return {
          ok: true,
          transcript,
          confidence,
          response,
          audioPlayed: true,
          execution: response.route?.execution ?? "conversation_only"
        };
      } finally {
        busy = false;
      }
    }
  };
}
