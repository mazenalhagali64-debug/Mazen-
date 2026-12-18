import "jsr:@supabase/functions-js/edge-runtime.d.ts";
import { createClient } from "npm:@supabase/supabase-js@2";

const headers = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "authorization, x-client-info, apikey, content-type",
  "Access-Control-Allow-Methods": "POST, OPTIONS",
  "Content-Type": "application/json",
  "Cache-Control": "no-store",
};
const appKeys: Record<string, string> = {
  "com.mataemna.customer": "customer",
  "com.mataemna.cashier": "cashier",
  "com.mataemna.driver": "driver",
};
const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers });

function parts(value: unknown): number[] | null {
  if (typeof value !== "string") return null;
  const raw = value.trim().replace(/^v/i, "").split(/[+-]/, 1)[0];
  if (!/^\d+(?:\.\d+){0,2}$/.test(raw)) return null;
  const values = raw.split(".").map(Number);
  while (values.length < 3) values.push(0);
  return values;
}
function isNewer(candidate: string, current: unknown): boolean {
  const a = parts(candidate), b = parts(current);
  if (!a || !b) return false;
  for (let i = 0; i < 3; i++) {
    if (a[i] !== b[i]) return a[i] > b[i];
  }
  return false;
}
function isNativeCompatible(required: string, current: unknown): boolean {
  if (required === "*") return true;
  const a = parts(required), b = parts(String(current ?? ""));
  return !!a && !!b && a.every((value, i) => value === b[i]);
}
async function isInRollout(deviceId: string, percent: number): Promise<boolean> {
  if (percent >= 100) return true;
  if (percent <= 0) return false;
  const hash = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(deviceId));
  return new DataView(hash).getUint32(0, false) % 100 < percent;
}

Deno.serve(async (req: Request) => {
  if (req.method === "OPTIONS") return new Response("ok", { headers });
  if (req.method !== "POST") return json({ message: "POST required" }, 405);

  try {
    const body = await req.json();
    const appKey = appKeys[String(body?.app_id ?? "")];
    const deviceId = String(body?.device_id ?? "");
    if (!appKey || deviceId.length < 8 || deviceId.length > 200) {
      return json({ message: "Unsupported app or device" }, 400);
    }

    const supabaseUrl = Deno.env.get("SUPABASE_URL");
    const serviceKey = Deno.env.get("SUPABASE_SERVICE_ROLE_KEY");
    if (!supabaseUrl || !serviceKey) return json({ message: "Update service unavailable" }, 503);

    const db = createClient(supabaseUrl, serviceKey, {
      auth: { persistSession: false, autoRefreshToken: false },
    });
    const channel = body?.channel === "beta" ? "beta" : "stable";
    const nativeVersion = String(body?.version_build ?? "");
    const currentBundle = typeof body?.version_name === "string" && body.version_name !== "builtin"
      ? body.version_name
      : nativeVersion;

    const { data: releases, error } = await db.from("app_releases")
      .select("version,native_version,download_path,sha256,rollout_percent")
      .eq("app_key", appKey)
      .eq("channel", channel)
      .eq("status", "published")
      .order("published_at", { ascending: false })
      .limit(50);

    if (error) {
      console.error("OTA release lookup failed:", error.message);
      return json({ message: "Update lookup failed" }, 503);
    }

    for (const release of releases ?? []) {
      if (!isNativeCompatible(String(release.native_version), nativeVersion)) continue;
      if (!isNewer(String(release.version), currentBundle)) continue;
      if (!await isInRollout(deviceId, Number(release.rollout_percent ?? 100))) continue;

      const downloadPath = String(release.download_path);
      let downloadUrl: string | null = null;

      try {
        const candidate = new URL(downloadPath);
        const allowedPublicPath = /^\/mazenalhagali64-debug\/Mazen-\/main\/mataemna-ota\/releases\/(customer|cashier|driver)-[0-9]+\\.[0-9]+\\.[0-9]+\\.zip$/.test(candidate.pathname);
        if (
          candidate.protocol === "https:" &&
          candidate.hostname === "raw.githubusercontent.com" &&
          allowedPublicPath &&
          candidate.pathname.includes("/" + appKey + "-")
        ) {
          downloadUrl = candidate.toString();
        }
      } catch {
        // Relative paths are private Supabase Storage object paths.
      }

      if (!downloadUrl) {
        const { data: signed, error: signedError } = await db.storage
          .from("ota-bundles")
          .createSignedUrl(downloadPath, 3600);
        if (signedError || !signed?.signedUrl) {
          console.error("OTA signed URL creation failed:", signedError?.message ?? "missing URL");
          return json({ message: "Bundle temporarily unavailable" }, 503);
        }
        downloadUrl = signed.signedUrl;
      }

      return json({
        version: String(release.version),
        url: downloadUrl,
        checksum: String(release.sha256),
      });
    }

    return json({ message: "No update available", error: "no_new_version_available" });
  } catch (error) {
    console.error("OTA request rejected:", error instanceof Error ? error.message : "unknown error");
    return json({ message: "Invalid update request" }, 400);
  }
});
