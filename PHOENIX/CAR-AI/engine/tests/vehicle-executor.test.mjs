import test from "node:test";
import assert from "node:assert/strict";
import { createVehicleExecutor } from "../src/vehicle-executor.mjs";

function setup({ capabilityStatus = "control_verified", authorized = true, verify = async () => ({ verified: true, state: { celsius: 22 } }) } = {}) {
  const calls = [];
  const adapter = {
    id: "oem-test-adapter",
    authorized,
    async execute(command) { calls.push(command); return { accepted: true }; },
    verify
  };
  const capabilityRegistry = {
    get(intent) {
      return { status: capabilityStatus, adapterId: "oem-test-adapter" };
    }
  };
  return { executor: createVehicleExecutor({ capabilityRegistry, adapter }), calls };
}

test("executes an allow-listed action only with verified capability and read-back", async () => {
  const { executor, calls } = setup();
  const result = await executor.execute({ intent: "climate.set_temperature", entities: { celsius: 22 } });
  assert.equal(result.status, "executed");
  assert.equal(result.verified, true);
  assert.equal(calls.length, 1);
});

test("never executes when OEM capability is unknown or merely simulated", async () => {
  const { executor, calls } = setup({ capabilityStatus: "simulated" });
  const result = await executor.execute({ intent: "climate.set_temperature", entities: { celsius: 22 } });
  assert.equal(result.reason, "vehicle_capability_not_verified");
  assert.equal(calls.length, 0);
});

test("rejects adapters without explicit OEM authorization", () => {
  assert.throws(() => setup({ authorized: false }), /authorized: true/);
});

test("does not execute intents outside the allow-list", async () => {
  const { executor, calls } = setup();
  const result = await executor.execute({ intent: "vehicle.unlock_doors", entities: {} });
  assert.equal(result.status, "not_supported");
  assert.equal(calls.length, 0);
});

test("reports unverified when vehicle state cannot be read back", async () => {
  const { executor } = setup({ verify: async () => ({ verified: false, reason: "state_mismatch" }) });
  const result = await executor.execute({ intent: "climate.set_temperature", entities: { celsius: 22 } });
  assert.equal(result.status, "unverified");
  assert.equal(result.reason, "state_mismatch");
});

test("does not execute a proposal that needs clarification", async () => {
  const { executor, calls } = setup();
  const result = await executor.execute({ intent: "climate.set_temperature", entities: { needsClarification: true } });
  assert.equal(result.reason, "proposal_not_actionable");
  assert.equal(calls.length, 0);
});
