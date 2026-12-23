const json = (data, status = 200) =>
  new Response(JSON.stringify(data), {
    status,
    headers: { "content-type": "application/json; charset=utf-8", "cache-control": "no-store" }
  });

const cors = {
  "access-control-allow-origin": "*",
  "access-control-allow-methods": "GET,POST,OPTIONS",
  "access-control-allow-headers": "content-type,authorization"
};

function withCors(response) {
  const headers = new Headers(response.headers);
  for (const [key, value] of Object.entries(cors)) headers.set(key, value);
  return new Response(response.body, { status: response.status, headers });
}

function authorized(request, env) {
  const expected = env.ADMIN_TOKEN;
  if (!expected) return false;
  return request.headers.get("authorization") === `Bearer ${expected}`;
}

function id() {
  return crypto.randomUUID();
}

export default {
  async fetch(request, env) {
    if (request.method === "OPTIONS") return withCors(new Response(null, { status: 204 }));

    const url = new URL(request.url);
    if (url.pathname === "/api/health" && request.method === "GET") {
      return withCors(json({ ok: true, service: "PHOENIX AI COUNCIL", version: "0.1.0", storage: Boolean(env.DB) }));
    }

    if (!url.pathname.startsWith("/api/")) {
      return env.ASSETS
        ? env.ASSETS.fetch(request)
        : withCors(new Response("PHOENIX AI COUNCIL API is running.", { status: 200 }));
    }

    if (!authorized(request, env)) return withCors(json({ error: "Unauthorized. Configure the ADMIN_TOKEN secret." }, 401));
    if (!env.DB) return withCors(json({ error: "D1 database binding DB is not configured." }, 503));

    try {
      if (url.pathname === "/api/tasks" && request.method === "GET") {
        const { results } = await env.DB.prepare(
          "SELECT id, title, prompt, status, created_at, updated_at FROM tasks ORDER BY created_at DESC LIMIT 100"
        ).all();
        return withCors(json({ tasks: results }));
      }

      if (url.pathname === "/api/tasks" && request.method === "POST") {
        const body = await request.json();
        const title = String(body.title || "").trim().slice(0, 160);
        const prompt = String(body.prompt || "").trim().slice(0, 12000);
        if (!title || !prompt) return withCors(json({ error: "title and prompt are required" }, 400));
        const taskId = id();
        const now = new Date().toISOString();
        await env.DB.prepare(
          "INSERT INTO tasks (id,title,prompt,status,created_at,updated_at) VALUES (?,?,?,?,?,?)"
        ).bind(taskId, title, prompt, "queued", now, now).run();
        return withCors(json({ id: taskId, title, status: "queued", created_at: now }, 201));
      }

      const responseMatch = url.pathname.match(/^\/api\/tasks\/([\w-]+)\/responses$/);
      if (responseMatch && request.method === "POST") {
        const taskId = responseMatch[1];
        const body = await request.json();
        const provider = String(body.provider || "").trim().slice(0, 60);
        const responseText = String(body.response || "").trim().slice(0, 30000);
        const round = Math.max(1, Math.min(10, Number(body.round_number) || 1));
        if (!provider || !responseText) return withCors(json({ error: "provider and response are required" }, 400));
        const task = await env.DB.prepare("SELECT id FROM tasks WHERE id = ?").bind(taskId).first();
        if (!task) return withCors(json({ error: "Task not found" }, 404));
        const responseId = id();
        await env.DB.prepare(
          "INSERT INTO model_responses (id,task_id,provider,round_number,response,created_at) VALUES (?,?,?,?,?,?)"
        ).bind(responseId, taskId, provider, round, responseText, new Date().toISOString()).run();
        await env.DB.prepare("UPDATE tasks SET status = ?, updated_at = ? WHERE id = ?")
          .bind("in_review", new Date().toISOString(), taskId).run();
        return withCors(json({ id: responseId, task_id: taskId, provider, round_number: round }, 201));
      }

      const detailMatch = url.pathname.match(/^\/api\/tasks\/([\w-]+)$/);
      if (detailMatch && request.method === "GET") {
        const task = await env.DB.prepare("SELECT * FROM tasks WHERE id = ?").bind(detailMatch[1]).first();
        if (!task) return withCors(json({ error: "Task not found" }, 404));
        const { results: responses } = await env.DB.prepare(
          "SELECT provider, round_number, response, created_at FROM model_responses WHERE task_id = ? ORDER BY round_number, created_at"
        ).bind(detailMatch[1]).all();
        const { results: decisions } = await env.DB.prepare(
          "SELECT decision, approved, created_at FROM decisions WHERE task_id = ? ORDER BY created_at DESC"
        ).bind(detailMatch[1]).all();
        return withCors(json({ task, responses, decisions }));
      }

      return withCors(json({ error: "Route not found" }, 404));
    } catch (error) {
      return withCors(json({ error: "Internal error", detail: String(error.message || error) }, 500));
    }
  }
};