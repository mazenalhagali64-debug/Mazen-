import test from "node:test";
import assert from "node:assert/strict";
import { routeIntent } from "../src/router.mjs";

const cases = [
  ["افتح بلور الشوفير", "windows.set", "driver", "open"],
  ["نزل القزاز اللي ورا يمين", "windows.set", "rear_right", "open"],
  ["سكر كل الشبابيك", "windows.set", "all", "close"],
  ["افتح سقف البلور", "roof.open_or_vent"],
  ["رجع السقف", "roof.close"],
  ["بردان", "climate.warm"],
  ["شوبان", "climate.cool"],
  ["ما عم شوف من الضباب", "climate.defog"],
  ["علي الصوت شوي", "media.volume"],
  ["وطي الصوت", "media.volume"],
  ["سكّت الموسيقى", "media.mute"],
  ["الأغنية الجاية", "media.next"],
  ["بدي روح على حمص", "navigation.destination"],
  ["قديش باقي", "navigation.trip_status"],
  ["كم البنزين", "vehicle.range_status"]
];

for (const [phrase, expectedIntent, expectedTarget, expectedOperation] of cases) {
  test(phrase, () => {
    const actual = routeIntent(phrase);
    assert.equal(actual.intent, expectedIntent);
    if (expectedTarget) assert.equal(actual.entities.target, expectedTarget);
    if (expectedOperation) assert.equal(actual.entities.operation, expectedOperation);
    assert.equal(actual.execution, "proposal_only");
  });
}

test("ambiguous window request asks for target", () => {
  const actual = routeIntent("افتح الشباك");
  assert.equal(actual.intent, "windows.clarify_target");
});

test("unknown utterance does not invent an action", () => {
  const actual = routeIntent("اعمل الشي اللي حكينا عنه");
  assert.equal(actual.intent, "unknown");
  assert.equal(actual.execution, "proposal_only");
});

test("cancel phrase cancels pending proposal", () => {
  assert.equal(routeIntent("لا خلاص الغي").intent, "conversation.cancel_pending");
});

test("contextual follow-up requires a known previous target", () => {
  const actual = routeIntent("نزله شوي", { lastTarget: "driver" });
  assert.equal(actual.intent, "conversation.follow_up");
  assert.equal(actual.entities.referenceTarget, "driver");
});


test("parses numeric cabin temperature in Arabic digits", () => {\n  const actual = routeIntent("خلي المكيف على ٢٢");\n  assert.equal(actual.intent, "climate.set_temperature");\n  assert.equal(actual.entities.celsius, 22);\n  assert.equal(actual.execution, "proposal_only");\n});\n\ntest("parses temperature when phrased as a cabin setting", () => {\n  const actual = routeIntent("ظبط درجة الحرارة 19");\n  assert.equal(actual.intent, "climate.set_temperature");\n  assert.equal(actual.entities.celsius, 19);\n});\n\ntest("asks for clarification when temperature is outside the supported request range", () => {\n  const actual = routeIntent("خلي المكيف على ٤٠");\n  assert.equal(actual.intent, "climate.set_temperature");\n  assert.equal(actual.entities.needsClarification, true);\n});\n\nconst climateCases = [
  ["طفي المروحة", "climate.fan_off"],
  ["شغل تدوير الهوا", "climate.recirculation", true],
  ["دخل هوا من برا", "climate.recirculation", false],
  ["حالة المكيف", "climate.status"],
  ["شغل الديفروست", "climate.defrost"]
];

for (const [phrase, expectedIntent, expectedEnabled] of climateCases) {
  test(`climate phrase: ${phrase}`, () => {
    const actual = routeIntent(phrase);
    assert.equal(actual.intent, expectedIntent);
    if (expectedEnabled !== undefined) assert.equal(actual.entities.enabled, expectedEnabled);
    assert.equal(actual.execution, "proposal_only");
  });
}