import test from "node:test";
import assert from "node:assert/strict";
import { createRuntimeGovernor, estimateAssetBytes, fitsAssetBudget } from "../src/runtime-governor.mjs";

function adapters() {
  const events = [];
  return {
    events,
    recognizer: {
      offline: true,
      async load() { events.push("load-asr"); },
      async unload() { events.push("unload-asr"); },
      async transcribe(audio) { events.push("asr"); return { text: String(audio), confidence: 0.9 }; }
    },
    synthesizer: {
      offline: true,
      async load() { events.push("load-tts"); },
      async unload() { events.push("unload-tts"); },
      async synthesize(text) { events.push("tts"); return { text }; }
    }
  };
}

test("wake does not load models; ASR and TTS load only on first use", async () => {
  const a = adapters(), g = createRuntimeGovernor();
  await g.wake();
  assert.deepEqual(g.snapshot.loadedModels, []);
  const heard = await g.runRecognition(a.recognizer, "مرحبا");
  assert.equal(heard.ok, true);
  const spoken = await g.runSynthesis(a.synthesizer, heard.value.text);
  assert.equal(spoken.value.text, "مرحبا");
  assert.deepEqual(a.events, ["load-asr", "asr", "load-tts", "tts"]);
});

test("reuses models in an active session and unloads them on sleep", async () => {
  const a = adapters(), g = createRuntimeGovernor();
  await g.wake();
  await g.runRecognition(a.recognizer, "one");
  await g.runRecognition(a.recognizer, "two");
  assert.equal(a.events.filter(x => x === "load-asr").length, 1);
  assert.equal((await g.sleep()).asleep, true);
  assert.deepEqual(g.snapshot.loadedModels, []);
  assert.equal(a.events.at(-1), "unload-asr");
});

test("memory pressure unloads TTS before ASR", async () => {
  const a = adapters(), g = createRuntimeGovernor();
  await g.wake();
  await g.runRecognition(a.recognizer, "hello");
  await g.runSynthesis(a.synthesizer, "hi");
  await g.trimMemory();
  assert.deepEqual(a.events.slice(-2), ["unload-tts", "unload-asr"]);
});

test("requires wake and rejects adapters that are not explicitly offline", async () => {
  const g = createRuntimeGovernor();
  await assert.rejects(() => g.runRecognition({ offline: true, async transcribe() {} }, "x"), /asleep/);
  await g.wake();
  await assert.rejects(() => g.runRecognition({ offline: false, async transcribe() {} }, "x"), /offline: true/);
});

test("allows only one inference at a time", async () => {
  const a = adapters();
  let release;
  a.recognizer.transcribe = () => new Promise(resolve => { release = resolve; });
  const g = createRuntimeGovernor();
  await g.wake();
  const first = g.runRecognition(a.recognizer, "first");
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(await g.runSynthesis(a.synthesizer, "second"), { ok: false, reason: "busy" });
  release("done");
  assert.equal((await first).ok, true);
  assert.equal(g.snapshot.busy, false);
});

test("checks measured model asset bytes against the hard installation budget", () => {
  const assets = [{ name: "asr", bytes: 100 }, { name: "tts", bytes: 150 }];
  assert.equal(estimateAssetBytes(assets), 250);
  assert.equal(fitsAssetBudget(assets, 250), true);
  assert.equal(fitsAssetBudget(assets, 249), false);
  assert.throws(() => estimateAssetBytes([{ bytes: -1 }]), /byte size/);
});
