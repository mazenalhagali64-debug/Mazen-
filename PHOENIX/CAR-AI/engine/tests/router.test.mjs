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
