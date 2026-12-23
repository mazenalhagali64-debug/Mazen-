import test from "node:test";
import assert from "node:assert/strict";
import { createConversationManager } from "../src/conversation.mjs";

const assistant = createConversationManager();

test("answers a Syrian Arabic greeting naturally", () => {
  const result = assistant.handle("مرحبا");
  assert.equal(result.intent, "conversation.greeting");
  assert.match(result.text, /كيف فيني ساعدك/);
});

test("responds politely to thanks", () => {
  assert.match(assistant.handle("يسلمو").text, /بالخدمة/);
});

test("asks which window when the target is missing", () => {
  const result = assistant.handle("افتح الشباك");
  assert.equal(result.kind, "clarification");
  assert.match(result.text, /أي شباك/);
});

test("confirms a navigation destination without starting navigation", () => {
  const result = assistant.handle("وديني على البيت");
  assert.equal(result.kind, "proposal");
  assert.match(result.text, /البيت/);
  assert.equal(result.route.execution, "proposal_only");
});

test("does not invent an action for unknown speech", () => {
  const result = assistant.handle("كلام غير واضح");
  assert.equal(result.kind, "clarification");
  assert.match(result.text, /ما بدي خمّن/);
});

test("responds safely to cancellation", () => {
  assert.match(assistant.handle("كنسل").text, /ألغيت الطلب/);
});
