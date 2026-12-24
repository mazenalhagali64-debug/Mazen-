[Reading 85 lines from start (total: 85 lines, 0 remaining)]

import { normalizeArabic } from "./normalizer.mjs";
import { routeIntent } from "./router.mjs";

const includes = (text, phrases) => phrases.some(phrase => text.includes(normalizeArabic(phrase)));

function spokenForRoute(route) {
  const { intent, entities = {} } = route;
  if (intent === "conversation.cancel_pending") return "تمام، ألغيت الطلب.";
  if (intent === "conversation.correction") return "ولا يهمك، وضّحلي شو قصدك.";
  if (intent === "windows.clarify_target") return "أكيد. أي شباك تقصد: شباكك، شباك الراكب، ولا الشبابيك الخلفية؟";
  if (intent === "navigation.destination") {
    return entities.destination
      ? `تمام، تقصد نروح على ${entities.destination}؟`
      : "لوين بتحب نروح؟";
  }
  if (intent === "navigation.trip_status") return "بشيّكلك على الوقت والمسافة المتبقية إذا الملاحة متصلة.";
  if (intent === "navigation.current_location") return "بحددلك موقعنا إذا خدمة الموقع متاحة.";
  if (intent.startsWith("windows.")) return entities.operation === "close"
    ? "فهمت، طلبك تسكير الشباك. التنفيذ بيتأكد أولاً من دعم السيارة."
    : "فهمت، طلبك فتح الشباك. التنفيذ بيتأكد أولاً من دعم السيارة.";
  if (intent === "climate.ac_power") {
    return entities.enabled
      ? "تمام، طلبك تشغيل المكيف. بتأكد من دعم السيارة قبل أي تغيير."
      : "تمام، طلبك إطفاء المكيف. بتأكد من دعم السيارة قبل أي تغيير.";
  }
  if (intent === "climate.set_temperature") {
    if (entities.needsClarification) return "درجة الحرارة المطلوبة خارج المجال المعتاد. شو الدرجة اللي بدك ياها بين 16 و30؟";
    return `تمام، طلبك ضبط المكيف على ${entities.celsius} درجة. التنفيذ بيتأكد أولاً من دعم السيارة.`;
  }
  if (intent === "climate.fan_adjust" && entities.mode === "set_level") {
    if (entities.needsClarification) return "درجة المروحة المطلوبة مو واضحة أو خارج المجال المدعوم. شو الرقم اللي بدك ياه؟";
    return "تمام، طلبك ضبط سرعة المروحة على " + entities.level + ". بتأكد من مستويات السيارة قبل التنفيذ.";
  }
  if (intent === "climate.air_direction") {
    const labels = { face: "الوجه", feet: "الرجلين", windshield: "الزجاج الأمامي", face_and_feet: "الوجه والرجلين" };
    return "تمام، طلبك توجيه الهوا نحو " + (labels[entities.direction] || "الاتجاه المطلوب") + ". التنفيذ مرتبط بخيارات المكيف المدعومة.";
  }
  if (intent.startsWith("climate.")) return "وصلت فكرتك بخصوص المكيف. بتأكد من دعم السيارة قبل أي تغيير.";
  if (intent === "media.now_playing") return "بشوفلك اسم الأغنية أو المصدر إذا معلومات الميديا متاحة.";
  if (intent === "media.source") return "تمام، طلبك تحويل مصدر الصوت إلى " + entities.source + ". التنفيذ بيتأكد من المصادر المتاحة.";
  if (intent === "media.radio_station") return entities.stationName
    ? "طلبت إذاعة " + entities.stationName + ". بتأكد إذا المحطة متاحة قبل التبديل."
    : "أي إذاعة بتحب تسمع؟";
  if (intent.startsWith("media.")) return "تمام، فهمت طلبك للموسيقى والصوت.";
  if (intent.startsWith("roof.")) return "فهمت طلبك للسقف الزجاجي. لازم نتأكد من حالة السيارة ودعم الوظيفة أولاً.";
  if (intent.startsWith("display.")) return "تمام، طلب تعديل إضاءة الشاشة. التنفيذ مرتبط بإعدادات الشاشة المتاحة.";
  if (intent === "vehicle.door_status") return "بقدر أتأكد من الأبواب إذا السيارة بتوفر حالة موثوقة لكل باب. ما رح أفترض إنها مسكرة بدون قراءة البيانات.";
  if (intent === "vehicle.tyre_warning") return "بفحص ضغط الإطارات إذا نظام السيارة بيعرض قراءات موثوقة. إذا ما في بيانات، بخبرك بدل ما أخمّن.";
  if (intent === "vehicle.lighting_status") return "بقدر أراجع حالة الأنوار إذا كانت بياناتها متاحة من واجهة السيارة.";
  if (intent === "vehicle.warning_explain") return "خليني أقرأ التحذير من الشاشة أو من بيانات السيارة الموثوقة قبل ما أفسّره.";
  if (intent === "vehicle.range_status") return "بقدر أعطيك المدى إذا كانت بيانات الوقود متاحة من مصدر موثوق.";
  if (intent.startsWith("places.")) return "بساعدك تلاقي المكان إذا كانت بيانات الموقع والخرائط متاحة.";
  if (intent.startsWith("parking.")) return "فهمت طلب الكاميرا. بعرضها فقط إذا كانت الواجهة الرسمية متاحة.";
  return "فهمت عليك، بس ما بدي خمّن. فيك تعيدها بطريقة تانية أو توضّحلي شو بدك؟";
}

export function createConversationManager({ router = routeIntent } = {}) {
  return {
    handle(input = "", context = {}) {
      const text = normalizeArabic(input);
      if (!text) return { kind: "clarification", text: "سامعك، احكيلي شو بتحب أعمل؟", intent: "conversation.prompt" };

      if (includes(text, ["مرحبا", "اهلا", "السلام عليكم", "يسعد صباحك", "يسعد مساك"])) {
        return { kind: "conversation", text: "أهلاً وسهلاً، نورت. كيف فيني ساعدك؟", intent: "conversation.greeting" };
      }
      if (includes(text, ["شكرا", "يسلمو", "تسلم", "مشكور"])) {
        return { kind: "conversation", text: "أهلاً وسهلاً، بالخدمة.", intent: "conversation.thanks" };
      }
      if (includes(text, ["تصبح على خير", "باي", "مع السلامة"])) {
        return { kind: "conversation", text: "الله معك، دير بالك عالطريق.", intent: "conversation.goodbye" };
      }
      if (includes(text, ["كيفك", "شو اخبارك", "كيف الامور"])) {
        return { kind: "conversation", text: "تمام، جاهز ساعدك. إنت كيفك؟", intent: "conversation.small_talk" };
      }

      const route = router(input, context);
      return {
        kind: route.intent === "unknown" || route.intent.endsWith("clarify_target") ? "clarification" : "proposal",
        intent: route.intent,
        text: spokenForRoute(route),
        route
      };
    }
  };
}
