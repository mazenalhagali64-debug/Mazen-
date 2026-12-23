const DEFAULT_COOLDOWN_MS = 90_000;

/**
 * Local greeting policy only. Integrators must supply trusted events.
 * This module does not read Android sensors, vehicle buses, or microphones.
 */
export function createWelcomeCoordinator({ cooldownMs = DEFAULT_COOLDOWN_MS, enabled = true } = {}) {
  let lastGreetingAt = Number.NEGATIVE_INFINITY;

  return {
    onEvent(event, now = Date.now()) {
      if (!enabled) return { speak: false, reason: "disabled" };
      if (!event || typeof event.type !== "string") {
        return { speak: false, reason: "invalid_event" };
      }

      let phrase;
      if (event.type === "driver_door_opened" && event.trusted === true) {
        phrase = "أهلاً وسهلاً، نورت. جاهز للرحلة؟";
      } else if (event.type === "head_unit_started") {
        phrase = "مرحباً، أنا في خدمتك. كيف فيني ساعدك؟";
      } else if (event.type === "voice_key_pressed") {
        phrase = "تفضل، سامعك.";
      } else {
        return { speak: false, reason: "unsupported_or_untrusted_trigger" };
      }

      if (now - lastGreetingAt < cooldownMs) {
        return { speak: false, reason: "cooldown" };
      }

      lastGreetingAt = now;
      return { speak: true, phrase, trigger: event.type, mode: "offline_tts_required" };
    },
    reset() {
      lastGreetingAt = Number.NEGATIVE_INFINITY;
    }
  };
}
