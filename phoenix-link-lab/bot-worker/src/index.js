export default {
  async fetch(request, env) {
    const cors = {
      "Access-Control-Allow-Origin": env.ALLOWED_ORIGIN || "null",
      "Access-Control-Allow-Methods": "POST, OPTIONS",
      "Access-Control-Allow-Headers": "Content-Type, X-Phoenix-Key",
      "Vary": "Origin"
    };
    if (request.method === "OPTIONS") return new Response(null, { headers: cors });
    const url = new URL(request.url);
    if (url.pathname === "/health" && request.method === "GET") {
      return Response.json({ ok: true, service: "PHOENIX Telegram notifier" });
    }
    if (url.pathname !== "/notify" || request.method !== "POST") {
      return Response.json({ error: "Not found" }, { status: 404, headers: cors });
    }
    if (!env.PHOENIX_API_KEY || request.headers.get("X-Phoenix-Key") !== env.PHOENIX_API_KEY) {
      return Response.json({ error: "Unauthorized" }, { status: 401, headers: cors });
    }
    if (!env.TELEGRAM_BOT_TOKEN || !env.TELEGRAM_CHAT_ID) {
      return Response.json({ error: "Bot secrets are not configured" }, { status: 503, headers: cors });
    }
    let body;
    try { body = await request.json(); } catch {
      return Response.json({ error: "Invalid JSON" }, { status: 400, headers: cors });
    }
    const assetId = typeof body.assetId === "string" ? body.assetId.trim().slice(0, 40) : "";
    const action = body.action;
    const time = typeof body.time === "string" ? body.time.slice(0, 40) : new Date().toISOString();
    if (!assetId || !["تسليم", "استلام"].includes(action)) {
      return Response.json({ error: "Invalid device event" }, { status: 400, headers: cors });
    }
    const message = [
      "🔔 PHOENIX — إشعار حركة جهاز",
      "رقم الأصل: " + assetId,
      "الحركة: " + action,
      "الوقت: " + time
    ].join("\n");
    const tg = await fetch("https://api.telegram.org/bot" + env.TELEGRAM_BOT_TOKEN + "/sendMessage", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ chat_id: env.TELEGRAM_CHAT_ID, text: message })
    });
    const result = await tg.json().catch(() => ({}));
    if (!tg.ok || !result.ok) {
      return Response.json({ error: "Telegram delivery failed" }, { status: 502, headers: cors });
    }
    return Response.json({ ok: true, sent: true }, { headers: cors });
  }
};
