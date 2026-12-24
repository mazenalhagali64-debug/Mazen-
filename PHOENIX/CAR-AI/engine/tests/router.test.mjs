[Reading 171 lines from start (total: 171 lines, 0 remaining)]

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


test("parses numeric cabin temperature in Arabic digits", () => {
  const actual = routeIntent("خلي المكيف على ٢٢");
  assert.equal(actual.intent, "climate.set_temperature");
  assert.equal(actual.entities.celsius, 22);
  assert.equal(actual.execution, "proposal_only");
});

test("parses temperature when phrased as a cabin setting", () => {
  const actual = routeIntent("ظبط درجة الحرارة 19");
  assert.equal(actual.intent, "climate.set_temperature");
  assert.equal(actual.entities.celsius, 19);
});

test("asks for clarification when temperature is outside the supported request range", () => {
  const actual = routeIntent("خلي المكيف على ٤٠");
  assert.equal(actual.intent, "climate.set_temperature");
  assert.equal(actual.entities.needsClarification, true);
});

test("understands a now-playing question", () => {
  const actual = routeIntent("شو عم يشتغل");
  assert.equal(actual.intent, "media.now_playing");
  assert.equal(actual.execution, "proposal_only");
});

test("selects Bluetooth as the requested media source", () => {
  const actual = routeIntent("حول على بلوتوث");
  assert.equal(actual.intent, "media.source");
  assert.equal(actual.entities.source, "bluetooth");
});

test("selects radio as the requested media source", () => {
  const actual = routeIntent("شغل الراديو");
  assert.equal(actual.intent, "media.source");
  assert.equal(actual.entities.source, "radio");
});

test("extracts a requested radio station name", () => {
  const actual = routeIntent("حط اذاعة شام اف ام");
  assert.equal(actual.intent, "media.radio_station");
  assert.equal(actual.entities.stationName, "شام اف ام");
});

test("understands a request to check door status", () => {
  const actual = routeIntent("في باب مفتوح؟");
  assert.equal(actual.intent, "vehicle.door_status");
  assert.equal(actual.execution, "proposal_only");
});

test("understands a tyre pressure question without claiming a reading", () => {
  const actual = routeIntent("قديش ضغط الدواليب");
  assert.equal(actual.intent, "vehicle.tyre_warning");
  assert.equal(actual.entities.detail, "tyre_pressure");
  assert.equal(actual.execution, "proposal_only");
});

test("understands an exterior lighting status question", () => {
  const actual = routeIntent("حالة الانوار");
  assert.equal(actual.intent, "vehicle.lighting_status");
  assert.equal(actual.execution, "proposal_only");
});

test("parses a requested numeric fan level", () => {
  const actual = routeIntent("خلي سرعة المروحة على ٣");
  assert.equal(actual.intent, "climate.fan_adjust");
  assert.equal(actual.entities.mode, "set_level");
  assert.equal(actual.entities.level, 3);
  assert.equal(actual.execution, "proposal_only");
});

test("asks for clarification for an unsupported fan level", () => {
  const actual = routeIntent("ظبط المروحة على ١٢");
  assert.equal(actual.intent, "climate.fan_adjust");
  assert.equal(actual.entities.needsClarification, true);
});

test("maps airflow to face", () => {
  assert.equal(routeIntent("الهوا على وجهي").entities.direction, "face");
});

test("maps airflow to feet", () => {
  assert.equal(routeIntent("الهوا على رجلي").entities.direction, "feet");
});

test("maps airflow to windshield", () => {
  assert.equal(routeIntent("وجه الهوا على الزجاج").entities.direction, "windshield");
});

test("requests air conditioning on", () => {
  const actual = routeIntent("شغل المكيف");
  assert.equal(actual.intent, "climate.ac_power");
  assert.equal(actual.entities.enabled, true);
  assert.equal(actual.execution, "proposal_only");
});

test("requests air conditioning off", () => {
  const actual = routeIntent("طفي المكيف");
  assert.equal(actual.intent, "climate.ac_power");
  assert.equal(actual.entities.enabled, false);
});

const climateCases = [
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
