const DIACRITICS = /[\u064B-\u065F\u0670]/g;
const TATWEEL = /\u0640/g;
const PUNCTUATION = /[.,!?،؛:()[\]{}"'“”‘’…ـ]/g;

const TOKEN_ALIASES = new Map([
  ["قزاز", "زجاج"],
  ["القزاز", "الزجاج"],
  ["شباك", "نافذة"],
  ["الشباك", "النافذة"],
  ["شبابيك", "نوافذ"],
  ["بلور", "زجاج"],
  ["البلور", "الزجاج"],
  ["وراني", "خلفي"],
  ["وراء", "خلف"],
  ["ورا", "خلف"],
  ["عاليمين", "على اليمين"],
  ["عالشمال", "على اليسار"],
  ["شوفير", "سائق"],
  ["الشوفير", "السائق"],
  ["راكب", "راكب"],
  ["شوبان", "حر"],
  ["حران", "حر"],
  ["بردان", "بارد"],
  ["دفيني", "تدفئة"],
  ["وديني", "اذهب"],
  ["خذني", "اذهب"],
  ["روحني", "اذهب"]
]);

export function normalizeArabic(input = "") {
  let text = String(input)
    .normalize("NFKC")
    .replace(DIACRITICS, "")
    .replace(TATWEEL, "")
    .replace(/[أإآٱ]/g, "ا")
    .replace(/ى/g, "ي")
    .replace(/ؤ/g, "و")
    .replace(/ئ/g, "ي")
    .replace(PUNCTUATION, " ")
    .replace(/[\u200B-\u200F\uFEFF]/g, " ")
    .replace(/\s+/g, " ")
    .trim();

  const tokens = text.split(" ").filter(Boolean);
  return tokens.map(token => TOKEN_ALIASES.get(token) ?? token).join(" ");
}

export function hasAny(text, phrases) {
  return phrases.some(phrase => text.includes(normalizeArabic(phrase)));
}
