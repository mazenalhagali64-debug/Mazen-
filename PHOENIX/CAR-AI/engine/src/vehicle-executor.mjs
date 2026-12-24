const EXECUTABLE_INTENTS = new Set([
  "climate.set_temperature",
  "climate.ac_power",
  "climate.fan_adjust",
  "climate.fan_off",
  "climate.air_direction",
  "climate.recirculation",
  "climate.defog",
  "climate.defrost",
  "media.volume",
  "media.mute",
  "media.play",
  "media.pause",
  "media.next",
  "media.previous",
  "media.source"
]);

/**
 * Executes only explicitly verified, allow-listed vehicle capabilities.
 * The adapter must be supplied by an authorized OEM integration and provide
 * a read-back verification method. This module never guesses Android intents,
 * broadcasts, package names, or privileged vehicle interfaces.
 */
export function createVehicleExecutor({ capabilityRegistry, adapter } = {}) {
  if (!capabilityRegistry || typeof capabilityRegistry.get !== "function") {
    throw new TypeError("capabilityRegistry must provide get(intent)");
  }
  if (!adapter || typeof adapter.execute !== "function" || typeof adapter.verify !== "function") {
    throw new TypeError("authorized vehicle adapter must provide execute() and verify()");
  }
  if (adapter.authorized !== true) {
    throw new TypeError("vehicle adapter must explicitly declare authorized: true");
  }

  return {
    async execute(proposal) {
      if (!proposal || typeof proposal.intent !== "string") {
        return { status: "rejected", reason: "invalid_proposal" };
      }
      if (proposal.status === "blocked" || proposal.entities?.needsClarification) {
        return { status: "rejected", reason: "proposal_not_actionable" };
      }
      if (!EXECUTABLE_INTENTS.has(proposal.intent)) {
        return { status: "not_supported", reason: "intent_not_allow_listed" };
      }

      const capability = capabilityRegistry.get(proposal.intent);
      if (!capability || capability.status !== "control_verified") {
        return { status: "not_supported", reason: "vehicle_capability_not_verified" };
      }
      if (capability.adapterId !== adapter.id) {
        return { status: "rejected", reason: "adapter_capability_mismatch" };
      }

      const command = Object.freeze({
        intent: proposal.intent,
        entities: Object.freeze({ ...(proposal.entities ?? {}) })
      });
      const execution = await adapter.execute(command);
      if (!execution || execution.accepted !== true) {
        return { status: "failed", reason: execution?.reason ?? "vehicle_rejected_command" };
      }

      const verification = await adapter.verify(command, execution);
      if (!verification || verification.verified !== true) {
        return { status: "unverified", reason: verification?.reason ?? "readback_not_confirmed" };
      }
      return {
        status: "executed",
        verified: true,
        intent: proposal.intent,
        result: verification.state ?? null
      };
    }
  };
}
