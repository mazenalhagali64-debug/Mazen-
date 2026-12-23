import test from "node:test";
import assert from "node:assert/strict";
import { createWelcomeCoordinator } from "../src/welcome.mjs";

test("trusted driver door event welcomes the driver", () => {
  const welcome = createWelcomeCoordinator();
  const result = welcome.onEvent({ type: "driver_door_opened", trusted: true }, 1000);
  assert.equal(result.speak, true);
  assert.match(result.phrase, /أهلاً وسهلاً/);
});

test("untrusted door event never triggers a greeting", () => {
  const welcome = createWelcomeCoordinator();
  const result = welcome.onEvent({ type: "driver_door_opened", trusted: false }, 1000);
  assert.equal(result.speak, false);
});

test("head unit start is a fallback greeting", () => {
  const welcome = createWelcomeCoordinator();
  assert.equal(welcome.onEvent({ type: "head_unit_started" }, 1000).speak, true);
});

test("duplicate events inside cooldown do not repeat", () => {
  const welcome = createWelcomeCoordinator();
  assert.equal(welcome.onEvent({ type: "head_unit_started" }, 1000).speak, true);
  const duplicate = welcome.onEvent({ type: "driver_door_opened", trusted: true }, 2000);
  assert.equal(duplicate.speak, false);
  assert.equal(duplicate.reason, "cooldown");
});

test("voice key greeting is short", () => {
  const welcome = createWelcomeCoordinator();
  assert.equal(welcome.onEvent({ type: "voice_key_pressed" }, 1000).phrase, "تفضل، سامعك.");
});
