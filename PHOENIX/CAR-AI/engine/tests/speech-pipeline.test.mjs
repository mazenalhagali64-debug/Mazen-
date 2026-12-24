import test from "node:test";
import assert from "node:assert/strict";
import { createSpeechPipeline } from "../src/speech-pipeline.mjs";

function setup(overrides = {}) {
  const spoken = [];
  const recognizer = {
    offline: true,
    async transcribe() { return { text: "مرحبا", confidence: 0.96 }; }
  };
  const synthesizer = {
    offline: true,
    async synthesize(text) { return { text }; }
  };
  const conversationManager = {
    handle(text) { return { text: text === "مرحبا" ? "أهلاً وسهلاً، كيف فيني ساعدك؟" : "تمام" }; }
  };
  const pipeline = createSpeechPipeline({
    recognizer, synthesizer, conversationManager,
    async playAudio(audio) { spoken.push(audio.text); },
    ...overrides
  });
  return { pipeline, spoken, recognizer, synthesizer, conversationManager };
}

test("rejects recognizers that do not explicitly promise offline operation", () => {
  assert.throws(() => createSpeechPipeline({
    recognizer: { async transcribe() {} },
    synthesizer: { offline: true, async synthesize() {} },
    conversationManager: { handle() {} }
  }), /offline: true/);
});

test("runs recognition, conversation, synthesis and playback locally", async () => {
  const { pipeline, spoken } = setup();
  const result = await pipeline.processAudio(new Uint8Array([1, 2, 3]));
  assert.equal(result.ok, true);
  assert.equal(result.transcript, "مرحبا");
  assert.match(spoken[0], /أهلاً وسهلاً/);
  assert.equal(result.execution, "conversation_only");
});

test("does not speak when recognition confidence is too low", async () => {
  const recognizer = { offline: true, async transcribe() { return { text: "افتح", confidence: 0.1 }; } };
  const { pipeline, spoken } = setup({ recognizer });
  const result = await pipeline.processAudio(new Uint8Array([1]));
  assert.equal(result.reason, "low_confidence");
  assert.equal(spoken.length, 0);
});

test("always releases the busy lock after adapter failure", async () => {
  const recognizer = { offline: true, async transcribe() { throw new Error("decoder failure"); } };
  const { pipeline } = setup({ recognizer });
  await assert.rejects(() => pipeline.processAudio(new Uint8Array([1])), /decoder failure/);
  assert.equal(pipeline.busy, false);
});

test("rejects overlapping audio requests", async () => {
  let release;
  const recognizer = {
    offline: true,
    transcribe() { return new Promise(resolve => { release = () => resolve({ text: "مرحبا", confidence: 0.9 }); }); }
  };
  const { pipeline } = setup({ recognizer });
  const first = pipeline.processAudio(new Uint8Array([1]));
  await new Promise(resolve => setImmediate(resolve));
  const second = await pipeline.processAudio(new Uint8Array([2]));
  assert.equal(second.reason, "busy");
  release();
  assert.equal((await first).ok, true);
});


test("awaits asynchronous conversation managers before synthesis", async () => {
  const spoken = [];
  const conversationManager = {
    async handle(text) {
      await new Promise(resolve => setImmediate(resolve));
      return { text: `رد محلي على: ${text}` };
    }
  };
  const { pipeline } = setup({ conversationManager, async playAudio(audio) { spoken.push(audio.text); } });
  const result = await pipeline.processAudio(new Uint8Array([1]));
  assert.equal(result.ok, true);
  assert.equal(result.response.text, "رد محلي على: مرحبا");
  assert.deepEqual(spoken, ["رد محلي على: مرحبا"]);
});
