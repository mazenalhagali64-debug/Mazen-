// Edge Function: admin-api — الوحيدة التي تستخدم service_role (من أسرار Supabase، ليس من الكود)
import { createClient } from 'https://esm.sh/@supabase/supabase-js@2'

const cors = { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Headers': 'authorization, x-client-info, apikey, content-type' }
const json = (b: unknown, s = 200) => new Response(JSON.stringify(b), { status: s, headers: { ...cors, 'Content-Type': 'application/json' } })
const EMAIL = /^[^\s@]+@[^\s@]+\.[^\s@]+$/


async function whatsappGatewayRequest(path: string, method = 'GET') {
  const base = Deno.env.get('WHATSAPP_GATEWAY_URL') ?? ''
  const token = Deno.env.get('WHATSAPP_GATEWAY_TOKEN') ?? ''
  if (!base.startsWith('https://') || token.length < 32) {
    throw new Error('خدمة واتساب غير مهيأة بأمان على الخادم.')
  }
  const target = new URL(path, base.endsWith('/') ? base : base + '/')
  const response = await fetch(target, {
    method,
    headers: { Authorization: 'Bearer ' + token, Accept: 'application/json' },
    signal: AbortSignal.timeout(8000)
  })
  const payload = await response.json().catch(() => ({}))
  if (!response.ok) {
    const error = response.status === 404 ? 'رمز QR غير متاح أو انتهت صلاحيته.' :
      response.status === 429 ? 'انتظر قليلاً قبل طلب رمز جديد.' :
      response.status === 409 ? 'واتساب متصل بالفعل.' : 'تعذّر التواصل مع خدمة واتساب.'
    throw new Error(error)
  }
  return payload
}

Deno.serve(async (req) => {
  if (req.method === 'OPTIONS') return new Response('ok', { headers: cors })
  try {
    const url = Deno.env.get('SUPABASE_URL')!, anon = Deno.env.get('SUPABASE_ANON_KEY')!, service = Deno.env.get('SUPABASE_SERVICE_ROLE_KEY')!
    const userClient = createClient(url, anon, { global: { headers: { Authorization: req.headers.get('Authorization') ?? '' } } })
    const { data: { user } } = await userClient.auth.getUser()
    if (!user) return json({ error: 'سجّل دخول من جديد.' }, 401)
    const db = createClient(url, service)
    const { data: me } = await db.from('profiles').select('role,restaurant_id,is_active').eq('id', user.id).single()
    if (!me?.is_active || !['admin', 'cashier'].includes(me.role)) return json({ error: 'غير مسموح.' }, 403)
    const b = await req.json()
    const isAdmin = me.role === 'admin'

    if (['whatsappStatus', 'whatsappPairingStart', 'whatsappQr'].includes(b.action)) {
      if (!isAdmin) return json({ error: 'للأدمن فقط.' }, 403)
      try {
        if (b.action === 'whatsappStatus') {
          return json(await whatsappGatewayRequest('/v1/status'))
        }
        if (b.action === 'whatsappPairingStart') {
          return json(await whatsappGatewayRequest('/v1/pairing/start', 'POST'))
        }
        if (b.action === 'whatsappQr') {
          return json(await whatsappGatewayRequest('/v1/pairing/qr'))
        }
      } catch (e) {
        return json({ error: (e as Error).message || 'تعذّر الاتصال بخدمة واتساب.' }, 503)
      }
    }

    const mkUser = async (email: string, password: string, patch: Record<string, unknown>) => {
      if (!EMAIL.test(email ?? '')) throw new Error('البريد غير صحيح.')
      if (String(password ?? '').length < 8) throw new Error('كلمة السر 8 أحرف على الأقل.')
      const { data, error } = await db.auth.admin.createUser({ email, password, email_confirm: true })
      if (error) throw new Error(error.message.includes('already') ? 'هذا البريد مستخدم من قبل.' : 'تعذّر إنشاء الحساب.')
      const { error: e2 } = await db.from('profiles').update(patch).eq('id', data.user.id)
      if (e2) { await db.auth.admin.deleteUser(data.user.id); throw new Error('تعذّر ضبط الحساب.') }
      return data.user.id
    }

    if (b.action === 'createRestaurant') {
      if (!isAdmin) return json({ error: 'للأدمن فقط.' }, 403)
      const name = String(b.name ?? '').trim(); if (name.length < 2) return json({ error: 'اكتب اسم المطعم.' }, 400)
      const slug = 'r-' + crypto.randomUUID().slice(0, 8)
      const { data: r, error } = await db.from('restaurants').insert({ name, slug }).select('id').single()
      if (error) return json({ error: 'تعذّر إنشاء المطعم.' }, 400)
      try {
        const uid = await mkUser(b.email, b.password, { role: 'cashier', restaurant_id: r.id, full_name: b.cashier_name ?? null })
        return json({ ok: true, restaurant_id: r.id, cashier_id: uid })
      } catch (e) { await db.from('restaurants').delete().eq('id', r.id); return json({ error: (e as Error).message }, 400) }
    }

    if (b.action === 'createStaff') {   // سائق: الأدمن لأي مطعم، والكاشير لمطعمه فقط
      const rid = isAdmin ? b.restaurant_id : me.restaurant_id
      if (!rid) return json({ error: 'اختر المطعم.' }, 400)
      const uid = await mkUser(b.email, b.password, { role: 'driver', restaurant_id: rid, full_name: b.full_name ?? null, phone: b.phone ?? null })
      return json({ ok: true, user_id: uid })
    }

    if (b.action === 'resetPassword') {
      if (String(b.password ?? '').length < 8) return json({ error: 'كلمة السر 8 أحرف على الأقل.' }, 400)
      const { data: t } = await db.from('profiles').select('role,restaurant_id').eq('id', b.user_id).single()
      if (!t || !(isAdmin || (t.role === 'driver' && t.restaurant_id === me.restaurant_id))) return json({ error: 'غير مسموح.' }, 403)
      const { error } = await db.auth.admin.updateUserById(b.user_id, { password: b.password })
      return error ? json({ error: 'تعذّر تغيير كلمة السر.' }, 400) : json({ ok: true })
    }

    return json({ error: 'طلب غير معروف.' }, 400)
  } catch (e) { return json({ error: (e as Error).message || 'خطأ.' }, 400) }
})
