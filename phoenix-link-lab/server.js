const http = require("node:http");
const fs = require("node:fs");
const path = require("node:path");
const crypto = require("node:crypto");

const PORT = Number(process.env.PORT || 3000);
const BOT_TOKEN = process.env.TELEGRAM_BOT_TOKEN;
const CHAT_ID = process.env.TELEGRAM_CHAT_ID;
const ADMIN_KEY = process.env.PHOENIX_ADMIN_KEY;
const PAGE = path.join(__dirname, "index.html");
let recentRequests = [];

function json(res, status, data) {
  res.writeHead(status, { "content-type": "application/json; charset=utf-8", "cache-control": "no-store" });
  res.end(JSON.stringify(data));
}
function authorized(req) {
  const supplied = (req.headers.authorization || "").replace(/^Bearer\\s+/i, "");
  if (!ADMIN_KEY || !supplied) return false;
  const a = Buffer.from(supplied);
  const b = Buffer.from(ADMIN_KEY);
  return a.length === b.length && crypto.timingSafeEqual(a, b);
}
function readBody(req) {
  return new Promise((resolve, reject) => {
    let body = "";
    req.on("data", chunk => {
      body += chunk;
      if (body.length > 4096) reject(new Error("Request too large"));
    });
    req.on("end", () => {
      try { resolve(JSON.parse(body || "{}")); }
      catch { reject(new Error("Invalid JSON")); }
    });
    req.on("error", reject);
  });
}
async function sendTelegram(text) {
  const response = await fetch("https://api.telegram.org/bot" + BOT_TOKEN + "/sendMessage", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ chat_id: CHAT_ID, text })
  });
  const result = await response.json();
  if (!response.ok || !result.ok) throw new Error("Telegram delivery failed");
}

http.createServer(async (req, res) => {
  const url = new URL(req.url, "http://localhost");
  if (req.method === "GET" && (url.pathname === "/" || url.pathname === "/index.html")) {
    res.writeHead(200, { "content-type": "text/html; charset=utf-8", "cache-control": "no-store" });
    return fs.createReadStream(PAGE).pipe(res);
  }
  if (req.method === "GET" && url.pathname === "/health") return json(res, 200, { ok: true });
  if (req.method !== "POST" || url.pathname !== "/api/handover") return json(res, 404, { error: "Not found" });
  if (!authorized(req)) return json(res, 401, { error: "Unauthorized" });
  if (!BOT_TOKEN || !CHAT_ID || !ADMIN_KEY) return json(res, 503, { error: "Server is not configured" });

  const now = Date.now();
  recentRequests = recentRequests.filter(t => now - t < 60000);
  if (recentRequests.length >= 20) return json(res, 429, { error: "Please wait before sending more notices" });

  try {
    const data = await readBody(req);
    const assetId = typeof data.assetId === "string" ? data.assetId.trim() : "";
    const action = data.action;
    if (!/^[A-Za-z0-9_-]{2,40}$/.test(assetId)) return json(res, 400, { error: "Asset ID must be 2–40 letters, numbers, dashes or underscores" });
    if (action !== "issued" && action !== "returned") return json(res, 400, { error: "Invalid handover action" });
    const label = action === "issued" ? "Device issued" : "Device returned";
    const timestamp = new Date().toISOString();
    await sendTelegram("PHOENIX School Device Desk\\n" + label + "\\nAsset ID: " + assetId + "\\nTime: " + timestamp);
    recentRequests.push(now);
    return json(res, 200, { ok: true, message: label + " — " + assetId });
  } catch (error) {
    return json(res, 400, { error: error.message === "Request too large" ? error.message : "Could not process or deliver the notice" });
  }
}).listen(PORT, () => {
  console.log("PHOENIX device desk listening on port " + PORT);
});
