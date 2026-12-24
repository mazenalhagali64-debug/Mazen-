[Reading 173 lines from start (total: 173 lines, 0 remaining)]

import { normalizeArabic } from "./normalizer.mjs";

const contains = (text, list) => list.some(value => text.includes(normalizeArabic(value)));

function result(input, intent, entities = {}, confidence = 0.9, status = "simulated") {
  return {
    input,
    normalized: normalizeArabic(input),
    intent,
    entities,
    confidence,
    status,
    execution: "proposal_only",
    requiresVehicleCapabilityCheck: true
  };
}

const TARGETS = [
  { id: "rear_right", phrases: ["خلفي على اليمين", "خلفي يمين", "الوراني على اليمين", "الوراني يمين", "ورا يمين", "الزجاج الخلفي الايمن"] },
  { id: "rear_left", phrases: ["خلفي على اليسار", "خلفي يسار", "الوراني على اليسار", "الوراني يسار", "ورا يسار", "الزجاج الخلفي الايسر"] },
  { id: "front_passenger", phrases: ["الراكب", "قدام يمين", "الامامي الايمن", "جنب الراكب"] },
  { id: "driver", phrases: ["السائق", "الشوفير", "قدام يسار", "عندي", "جهتي", "زجاجي"] },
  { id: "all", phrases: ["كل الشبابيك", "كل النوافذ", "كل الزجاج", "كل البلور", "جميع النوافذ"] }
];

function windowTarget(text) {
  for (const target of TARGETS) {
    if (contains(text, target.phrases)) return target.id;
  }
  return null;
}

function parseNavigation(text, input) {
  const match = text.match(/(?:اذهب|بدي روح|خلينا نروح|على طريق)\s+(?:على|الى|ل)?\s*(.+)$/);
  if (!match) return null;
  const destination = match[1].trim();
  if (!destination || destination.length < 2) {
    return result(input, "navigation.destination", {}, 0.45);
  }
  return result(input, "navigation.destination", { destination }, 0.9);
}

export function routeIntent(input = "", context = {}) {
  const text = normalizeArabic(input);
  if (!text) return result(input, "unknown", { reason: "empty_input" }, 0);

  if (contains(text, ["الغاء", "كنسل", "لا خلاص", "وقف الامر", "تراجع"])) {
    return result(input, "conversation.cancel_pending", {}, 0.99);
  }

  if (contains(text, ["لا قصدي", "مو هي", "قصدي"])) {
    return result(input, "conversation.correction", { correctionText: text }, 0.75);
  }

  if (contains(text, ["افتح السقف", "افتح فتحة السقف", "سقف البلور", "ميل السقف", "هوّي السقف"])) {
    return result(input, "roof.open_or_vent", { requestedOperation: "open_or_vent" }, 0.88);
  }
  if (contains(text, ["سكر السقف", "اغلق السقف", "رجع السقف", "سكر فتحة السقف"])) {
    return result(input, "roof.close", { requestedOperation: "close" }, 0.92);
  }

  const target = windowTarget(text);
  const windowVerbOpen = contains(text, ["افتح", "نزل", "نزلي", "هوّي", "دخل هوا"]);
  const windowVerbClose = contains(text, ["سكر", "اغلق", "قفل", "ارفع", "طلع"]);
  if (target && (windowVerbOpen || windowVerbClose)) {
    return result(input, "windows.set", {
      operation: windowVerbClose ? "close" : "open",
      target
    }, 0.94);
  }
  if ((windowVerbOpen || windowVerbClose) && contains(text, ["زجاج", "نافذة", "شباك", "قزاز"])) {
    return result(input, "windows.clarify_target", {
      operation: windowVerbClose ? "close" : "open",
      missing: "target"
    }, 0.55);
  }

  if (contains(text, ["ازالة الضباب", "شغل مزيل الضباب", "ما عم شوف من الضباب", "الجام عم يغبش", "الزجاج مغبش"])) {
    return result(input, "climate.defog", {}, 0.9);
  }
  if (contains(text, ["مزيل الجليد", "شغل الديفروست", "فك الجليد عن الزجاج"])) {
    return result(input, "climate.defrost", {}, 0.88);
  }
  if (contains(text, ["طفي المروحة", "سكر المروحة", "وقف المروحة", "اطفئ المروحة"])) {
    return result(input, "climate.fan_off", {}, 0.9);
  }
  if (contains(text, ["شغل تدوير الهوا", "تدوير الهواء الداخلي", "سكر الهوا الخارجي"])) {
    return result(input, "climate.recirculation", { enabled: true }, 0.86);
  }
  if (contains(text, ["دخل هوا من برا", "جيب هوا خارجي", "افتح الهوا الخارجي"])) {
    return result(input, "climate.recirculation", { enabled: false }, 0.86);
  }
  if (contains(text, ["حالة المكيف", "شو وضع المكيف", "المكيف شغال"])) {
    return result(input, "climate.status", {}, 0.84);
  }
  if (contains(text, ["بردان", "الدنيا برد", "بارد", "دفيني", "شغل الدفا", "تدفئة", "حرارة اعلى"])) {
    return result(input, "climate.warm", {}, 0.9);
  }
  if (contains(text, ["شوبان", "حران", "الجو نار", "حر كتير", "بردلي السيارة", "شغل البارد", "تبريد"])) {
    return result(input, "climate.cool", {}, 0.9);
  }
  if (contains(text, ["خفف المروحة", "وطي المروحة", "زيد المروحة", "قوي الهوا", "خفف الهوا"])) {
    return result(input, "climate.fan_adjust", { direction: contains(text, ["زيد", "قوي"]) ? "up" : "down" }, 0.86);
  }
  if (contains(text, ["الهوا بوجهي", "غير اتجاه الهوا", "وجه الهوا", "الهوا على رجلي", "الهوا على وجهي"])) {
    return result(input, "climate.air_direction", { requestedDirection: text }, 0.78);
  }

  if (contains(text, ["علي الصوت", "ارفع الصوت", "الصوت واطي", "زيد الصوت"])) {
    return result(input, "media.volume", { direction: "up" }, 0.94);
  }
  if (contains(text, ["وطي الصوت", "خفض الصوت", "نزل الصوت"])) {
    return result(input, "media.volume", { direction: "down" }, 0.94);
  }
  if (contains(text, ["كتم الصوت", "سكّت الصوت", "سكت الموسيقى", "اسكت الموسيقى"])) {
    return result(input, "media.mute", { muted: true }, 0.94);
  }
  if (contains(text, ["رجع الصوت", "الغاء الكتم"])) {
    return result(input, "media.mute", { muted: false }, 0.94);
  }
  if (contains(text, ["الاغنية التالية", "الاغنية الجاية", "التالي"])) {
    return result(input, "media.next", {}, 0.88);
  }
  if (contains(text, ["الاغنية السابقة", "رجع الاغنية", "اللي قبل"])) {
    return result(input, "media.previous", {}, 0.88);
  }
  if (contains(text, ["شغل الموسيقى", "شغل الاغاني", "كمل الموسيقى"])) {
    return result(input, "media.play", {}, 0.9);
  }
  if (contains(text, ["وقف الموسيقى", "وقف الاغنية", "وقف التشغيل"])) {
    return result(input, "media.pause", {}, 0.9);
  }

  const navigation = parseNavigation(text, input);
  if (navigation) return navigation;
  if (contains(text, ["قديش باقي", "كم باقي", "امتى نوصل", "قديش للوجهة"])) {
    return result(input, "navigation.trip_status", {}, 0.88);
  }
  if (contains(text, ["وين نحنا", "وين انا", "موقعي الحالي"])) {
    return result(input, "navigation.current_location", {}, 0.86);
  }
  if (contains(text, ["اقرب محطة", "محطة بنزين قريبة", "وين في بنزين"])) {
    return result(input, "places.nearest_fuel", {}, 0.85);
  }
  if (contains(text, ["اقرب موقف", "وين اوقف", "موقف سيارات"])) {
    return result(input, "places.nearest_parking", {}, 0.85);
  }

  if (contains(text, ["افتح الكاميرا الخلفية", "كاميرا ورا", "عرض الكاميرا الخلفية"])) {
    return result(input, "parking.camera_view_request", {}, 0.82);
  }
  if (contains(text, ["خفف اضاءة الشاشة", "وطي سطوع الشاشة", "الشاشة قوية"])) {
    return result(input, "display.brightness_down", {}, 0.86);
  }
  if (contains(text, ["علي اضاءة الشاشة", "زيد سطوع الشاشة"])) {
    return result(input, "display.brightness_up", {}, 0.86);
  }
  if (contains(text, ["كم البنزين", "قديش بنزين", "كم المدى", "قديش بتمشي"])) {
    return result(input, "vehicle.range_status", {}, 0.86);
  }
  if (contains(text, ["في تحذير", "شو هاللمبة", "اشرح التحذير", "شو معنى الاشارة"])) {
    return result(input, "vehicle.warning_explain", {}, 0.82);
  }

  if (contains(text, ["نزله شوي", "زيد شوي", "كمل شوي"]) && context.lastTarget) {
    return result(input, "conversation.follow_up", {
      referenceTarget: context.lastTarget,
      requestedChange: text
    }, 0.7);
  }

  return result(input, "unknown", { reason: "no_confident_match" }, 0.2);
}

--- /home/mazen/phoenix-car-ai-work/PHOENIX/CAR-AI/engine/tests/router.test.mjs contents: ---
[Reading 70 lines from start (total: 70 lines, 0 remaining)]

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

[executed on device: mazen-Presario-CQ62-Notebook-PC (1b4ec4b1-85ee-468f-ae4e-7a50e9b2aa2f)]