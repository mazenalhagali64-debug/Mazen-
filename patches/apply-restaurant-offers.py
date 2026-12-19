#!/usr/bin/env python3
"""Apply the restaurant-offers feature to the archived Mataemna app source."""
from pathlib import Path
import sys

root = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
customer = root / "apps/customer/src/App.tsx"
customer_auth = root / "apps/customer/src/auth.ts"
cashier = root / "apps/cashier/src/App.tsx"
admin = root / "apps/admin/src/App.tsx"
customer_css = root / "apps/customer/src/styles.css"
cashier_css = root / "apps/cashier/src/styles.css"

def replace_once(path: Path, old: str, new: str):
    source = path.read_text(encoding="utf-8")
    if new in source:
        return
    if old not in source:
        raise SystemExit(f"patch anchor missing in {path}: {old[:90]!r}")
    path.write_text(source.replace(old, new, 1), encoding="utf-8")

def replace_section(path: Path, start: str, end: str, new: str):
    source = path.read_text(encoding="utf-8")
    if new.strip() in source:
        return
    a = source.find(start)
    b = source.find(end, a + len(start))
    if a < 0 or b < 0:
        raise SystemExit(f"section anchors missing in {path}: {start!r} / {end!r}")
    path.write_text(source[:a] + new.rstrip() + "\n\n" + source[b:], encoding="utf-8")

replace_once(customer_auth,
"""export async function ensureSession() {
  const { data } = await supabase.auth.getSession()
  if (data.session) return data.session
  const captchaToken = await getCaptcha()
  const { data: d, error } = await supabase.auth.signInAnonymously({ options: { captchaToken } })
  if (error) throw error
  return d.session!
}""",
"""export async function ensureSession() {
  const { data } = await supabase.auth.getSession()
  let session = data.session
  if (!session) {
    const captchaToken = await getCaptcha()
    const { data: d, error } = await supabase.auth.signInAnonymously({ options: { captchaToken } })
    if (error) throw error
    session = d.session!
  }
  const { data: profile, error: profileError } = await supabase.from('profiles').select('role').eq('id', session.user.id).maybeSingle()
  if (profileError || profile?.role !== 'customer') {
    await supabase.auth.signOut()
    throw new Error('هذا التطبيق مخصص لحسابات الزبائن فقط. افتح التطبيق المناسب لحسابك.')
  }
  return session
}""")

replace_once(customer,
"""ensureSession().then(() => setReady(true)).catch(() => setErr('تعذّر الاتصال. تأكد من الإنترنت ثم أعد المحاولة.'))""",
"""ensureSession().then(() => setReady(true)).catch((e) => setErr((e as Error).message || 'تعذّر الاتصال. تأكد من الإنترنت ثم أعد المحاولة.'))""")

replace_once(customer,
"""  const [active, setActive] = useState<string | null>(null)
  useEffect(() => {""",
"""  const [active, setActive] = useState<string | null>(null)
  const [offers, setOffers] = useState<any[]>([])
  useEffect(() => {""")

replace_once(customer,
"""    supabase.from('orders').select('id').in('status', ['pending', 'preparing', 'ready', 'on_the_way'])
      .order('created_at', { ascending: false }).limit(1).then(({ data }) => setActive(data?.[0]?.id ?? null))
  }, [])""",
"""    supabase.from('orders').select('id').in('status', ['pending', 'preparing', 'ready', 'on_the_way'])
      .order('created_at', { ascending: false }).limit(1).then(({ data }) => setActive(data?.[0]?.id ?? null))
    const loadOffers = async () => {
      const now = new Date().toISOString()
      const { data } = await supabase.from('restaurant_offers').select('*')
        .eq('is_active', true).lte('starts_at', now).gt('ends_at', now)
        .order('created_at', { ascending: false }).limit(30)
      const rows = data || []
      if (!rows.length) { setOffers([]); return }
      const ids = [...new Set(rows.map((x: any) => x.restaurant_id))]
      const { data: restaurants } = await supabase.from('restaurants').select('*').in('id', ids)
      const byId = new Map((restaurants || []).map((r: any) => [r.id, r]))
      setOffers(rows.map((o: any) => ({ ...o, restaurant: byId.get(o.restaurant_id) }))
        .filter((o: any) => o.restaurant?.is_active && !o.restaurant?.deleted_at))
    }
    void loadOffers()
  }, [])""")

replace_once(customer,
"""      {active && <button className="cta" style={{ width: '100%', marginBottom: 14 }} onClick={() => onTrack(active)}>تابع طلبك الحالي</button>}
      {list === null""",
"""      {active && <button className="cta" style={{ width: '100%', marginBottom: 14 }} onClick={() => onTrack(active)}>تابع طلبك الحالي</button>}
      {offers.length > 0 && <section className="offers-section">
        <div className="offers-heading"><span>العروض</span><small>عروض المطاعم</small></div>
        <div className="offers-list">{offers.map(o => <article className="offer-card" key={o.id}>
          <span className="offer-tag">عرض خاص</span><h3>{o.title}</h3>
          {o.description && <p>{o.description}</p>}
          <div className="offer-foot"><b>{o.restaurant.name}</b>
            <button className="offer-cta" onClick={() => onOpen(o.restaurant)}>شاهد المطعم</button></div>
        </article>)}</div>
      </section>}
      {list === null""")

replace_once(cashier,
"""    <div className="tabs">{[['orders', 'الطلبات'], ['menu', 'المنيو'], ['drivers', 'السائقون']].map(([k, l]) =>
      <button key={k} className={tab === k ? 'on' : ''} onClick={() => setTab(k)}>{l}{k === 'orders' && pend > 0 && <span className="cnt">{pend}</span>}</button>)}
      <button onClick={() => supabase.auth.signOut()}>خروج</button></div>
    <div style={{ display: tab === 'orders' ? 'block' : 'none' }}><Orders rid={r.id} onPending={setPend} /></div>
    {tab === 'menu' && <MenuTab rid={r.id} />}
    {tab === 'drivers' && <Drivers rid={r.id} />}""",
"""    <div className="tabs">{[['orders', 'الطلبات'], ['menu', 'المنيو'], ['offers', 'العروض'], ['drivers', 'السائقون']].map(([k, l]) =>
      <button key={k} className={tab === k ? 'on' : ''} onClick={() => setTab(k)}>{l}{k === 'orders' && pend > 0 && <span className="cnt">{pend}</span>}</button>)}
      <button onClick={() => supabase.auth.signOut()}>خروج</button></div>
    <div style={{ display: tab === 'orders' ? 'block' : 'none' }}><Orders rid={r.id} onPending={setPend} /></div>
    {tab === 'menu' && <MenuTab rid={r.id} />}
    {tab === 'offers' && <OffersTab rid={r.id} />}
    {tab === 'drivers' && <Drivers rid={r.id} />}""")

replace_section(admin, "function Rests() {", "function Reports() {", """
function Rests() {
  const blank = {
    name: '', category: 'مطاعم', description: '', phone: '', whatsapp: '', website: '',
    address: '', city: '', area: '', latitude: '', longitude: '', logo_url: '', cover_url: '',
    prep_minutes: '20', min_order: '0', delivery_fee: '0', delivery_radius_km: '5',
    delivery_enabled: true, pickup_enabled: false, opening_hours: {}, service_zones: [],
    cname: '', email: '', password: ''
  }
  const [list, setList] = useState<any[]>([]), [m, setM] = useState('')
  const [f, setF] = useState<any>(blank), [editing, setEditing] = useState('')
  const [g, setG] = useState({ rid: '', name: '', phone: '', email: '', password: '' })
  const load = () => supabase.from('restaurants').select('*').order('created_at', { ascending: false }).then(({ data }) => setList(data || []))
  useEffect(() => { load() }, [])
  const run = async (fn: () => Promise<any>, done?: () => void) => { setM(''); try { await fn(); done?.(); load(); setM('تم ✓') } catch (e) { setM((e as Error).message) } }
  const state = (r: any) => r.deleted_at ? 'مخفي' : r.is_active ? (r.is_open ? 'مفتوح' : 'مغلق') : 'معلّق'
  const set = (key: string, value: any) => setF((old: any) => ({ ...old, [key]: value }))
  const edit = (r: any) => {
    setEditing(r.id)
    setF({ ...blank, ...r, latitude: r.latitude ?? '', longitude: r.longitude ?? '',
      prep_minutes: String(r.prep_minutes ?? 20), min_order: String(r.min_order ?? 0),
      delivery_fee: String(r.delivery_fee ?? 0), delivery_radius_km: String(r.delivery_radius_km ?? 5),
      cname: '', email: '', password: '' })
    setM('')
  }
  const submit = () => {
    if (f.name.trim().length < 2) return setM('اكتب اسم المطعم.')
    if (!editing && (f.email.trim() || f.password) && (!f.email.trim() || f.password.length < 8))
      return setM('لإنشاء حساب كاشير أدخل البريد وكلمة سر من 8 أحرف على الأقل.')
    const payload = { ...f, cashier_name: f.cname, create_cashier: !editing && Boolean(f.email.trim() && f.password.length >= 8) }
    run(() => call(editing ? 'updateRestaurant' : 'createRestaurant', {
      ...payload, ...(editing ? { restaurant_id: editing } : {})
    }), () => { setF({ ...blank }); setEditing('') })
  }
  return (<div className="pad"><style>{".admin-rest-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px}.admin-rest-grid input{margin:4px 0 10px}.admin-rest-check{display:flex;align-items:center;gap:8px;margin:8px 0}.admin-rest-check input{width:auto;margin:0}.admin-cashier-fields{margin:12px 0;padding:12px;background:#F7F2EA;border-radius:12px}.admin-cashier-fields summary{font-weight:700;cursor:pointer}@media(max-width:480px){.admin-rest-grid{grid-template-columns:1fr}}"} </style>{m && <div className="err">{m}</div>}
    <div className="card"><div className="in">
      <b>{editing ? 'تعديل بيانات المطعم' : 'إضافة مطعم جديد'}</b>
      <label>اسم المطعم</label><input value={f.name} onChange={e => set('name', e.target.value)} />
      <label>التصنيف</label><input value={f.category} onChange={e => set('category', e.target.value)} placeholder="مطاعم، حلويات، مشروبات..." />
      <label>الوصف</label><textarea rows={2} value={f.description || ''} onChange={e => set('description', e.target.value)} />
      <div className="admin-rest-grid">
        <div><label>الهاتف</label><input value={f.phone || ''} onChange={e => set('phone', e.target.value)} /></div>
        <div><label>واتساب</label><input value={f.whatsapp || ''} onChange={e => set('whatsapp', e.target.value)} /></div>
        <div><label>الموقع الإلكتروني</label><input value={f.website || ''} onChange={e => set('website', e.target.value)} /></div>
        <div><label>رابط الشعار</label><input value={f.logo_url || ''} onChange={e => set('logo_url', e.target.value)} /></div>
        <div><label>رابط صورة الغلاف</label><input value={f.cover_url || ''} onChange={e => set('cover_url', e.target.value)} /></div>
        <div><label>المدينة</label><input value={f.city || ''} onChange={e => set('city', e.target.value)} /></div>
        <div><label>المنطقة</label><input value={f.area || ''} onChange={e => set('area', e.target.value)} /></div>
        <div><label>العنوان</label><input value={f.address || ''} onChange={e => set('address', e.target.value)} /></div>
        <div><label>خط العرض</label><input type="number" step="any" value={f.latitude} onChange={e => set('latitude', e.target.value)} /></div>
        <div><label>خط الطول</label><input type="number" step="any" value={f.longitude} onChange={e => set('longitude', e.target.value)} /></div>
        <div><label>مدة التحضير بالدقائق</label><input type="number" value={f.prep_minutes} onChange={e => set('prep_minutes', e.target.value)} /></div>
        <div><label>الحد الأدنى للطلب</label><input type="number" step="0.01" value={f.min_order} onChange={e => set('min_order', e.target.value)} /></div>
        <div><label>رسوم التوصيل</label><input type="number" step="0.01" value={f.delivery_fee} onChange={e => set('delivery_fee', e.target.value)} /></div>
        <div><label>نطاق التوصيل كم</label><input type="number" step="0.1" value={f.delivery_radius_km} onChange={e => set('delivery_radius_km', e.target.value)} /></div>
      </div>
      <label className="admin-rest-check"><input type="checkbox" checked={f.delivery_enabled} onChange={e => set('delivery_enabled', e.target.checked)} /> التوصيل متاح</label>
      <label className="admin-rest-check"><input type="checkbox" checked={f.pickup_enabled} onChange={e => set('pickup_enabled', e.target.checked)} /> الاستلام من المطعم متاح</label>
      {!editing && <details className="admin-cashier-fields"><summary>إنشاء حساب كاشير (اختياري)</summary>
        <input placeholder="اسم الكاشير" value={f.cname} onChange={e => set('cname', e.target.value)} />
        <input placeholder="بريد الكاشير" type="email" value={f.email} onChange={e => set('email', e.target.value)} />
        <input placeholder="كلمة السر (8 أحرف+)" type="password" value={f.password} onChange={e => set('password', e.target.value)} />
      </details>}
      <button className="cta" style={{ width: '100%', marginTop: 10 }} onClick={submit}>{editing ? 'حفظ تعديلات المطعم' : 'إضافة المطعم'}</button>
      {editing && <button className="ghost" style={{ width: '100%', marginTop: 8 }} onClick={() => { setEditing(''); setF({ ...blank }); setM('') }}>إلغاء التعديل</button>}
    </div></div>
    <div className="card"><div className="in"><b>إضافة سائق لمطعم</b>
      <select value={g.rid} onChange={e => setG({ ...g, rid: e.target.value })}><option value="">اختر المطعم</option>{list.filter(r => !r.deleted_at).map(r => <option key={r.id} value={r.id}>{r.name}</option>)}</select>
      <input placeholder="اسم السائق" value={g.name} onChange={e => setG({ ...g, name: e.target.value })} />
      <input placeholder="هاتف السائق" value={g.phone} onChange={e => setG({ ...g, phone: e.target.value })} />
      <input placeholder="بريد السائق" type="email" value={g.email} onChange={e => setG({ ...g, email: e.target.value })} />
      <input placeholder="كلمة السر (8 أحرف+)" type="password" value={g.password} onChange={e => setG({ ...g, password: e.target.value })} />
      <button onClick={() => run(() => call('createStaff', { restaurant_id: g.rid, full_name: g.name, phone: g.phone, email: g.email, password: g.password }), () => setG({ ...g, name: '', phone: '', email: '', password: '' }))}>أضف السائق</button></div></div>
    <h3 style={{ margin: '8px 0' }}>كل المطاعم</h3>
    {list.map(r => <div key={r.id} className="card"><div className="in"><div className="row"><b>{r.name}</b><span className="pill">{state(r)}</span></div>
      <div className="muted">{r.category || 'مطاعم'} · {r.city || ''} {r.area || ''}</div>
      <div className="acts"><button className="sm ghost" onClick={() => edit(r)}>تعديل البيانات</button>
        {!r.deleted_at && (r.is_active ? <button className="sm danger" onClick={() => confirm('تعليق المطعم؟ بيختفي من القائمة ويقفل.') && run(() => rpc('admin_set_restaurant', { p_id: r.id, p_active: false }))}>تعليق</button>
          : <button className="sm" onClick={() => run(() => rpc('admin_set_restaurant', { p_id: r.id, p_active: true }))}>تفعيل</button>)}
        {!r.deleted_at ? <button className="sm ghost" onClick={() => confirm('إخفاء المطعم؟ (ما بينحذف نهائياً)') && run(() => rpc('admin_set_restaurant', { p_id: r.id, p_active: false, p_deleted: true }))}>إخفاء</button>
          : <button className="sm" onClick={() => run(() => rpc('admin_set_restaurant', { p_id: r.id, p_active: true }))}>استرجاع</button>}</div></div></div>)}</div>)
}
""")

offers_component = """
function OffersTab({ rid }: { rid: string }) {
  const localDate = (d: Date) => {
    const x = new Date(d.getTime() - d.getTimezoneOffset() * 60000)
    return x.toISOString().slice(0, 16)
  }
  const [items, setItems] = useState<any[]>([])
  const [f, setF] = useState(() => ({ title: '', description: '', starts: localDate(new Date()), ends: localDate(new Date(Date.now() + 7 * 86400000)) }))
  const [message, setMessage] = useState('')
  const [busy, setBusy] = useState(false)
  const load = async () => {
    const { data, error } = await supabase.from('restaurant_offers').select('*').eq('restaurant_id', rid).order('created_at', { ascending: false })
    if (error) setMessage(errMsg(error))
    setItems(data || [])
  }
  useEffect(() => { void load() }, [rid])
  const add = async () => {
    setMessage('')
    if (f.title.trim().length < 2) return setMessage('اكتب عنواناً واضحاً للعرض.')
    if (!f.starts || !f.ends || new Date(f.ends) <= new Date(f.starts)) return setMessage('تاريخ انتهاء العرض يجب أن يكون بعد تاريخ بدايته.')
    setBusy(true)
    const { error } = await supabase.from('restaurant_offers').insert({
      restaurant_id: rid, title: f.title.trim(), description: f.description.trim() || null,
      starts_at: new Date(f.starts).toISOString(), ends_at: new Date(f.ends).toISOString(), is_active: true
    })
    setBusy(false)
    if (error) return setMessage(errMsg(error))
    setF({ title: '', description: '', starts: localDate(new Date()), ends: localDate(new Date(Date.now() + 7 * 86400000)) })
    setMessage('تم نشر العرض ✓'); void load()
  }
  const toggle = async (item: any) => {
    const { error } = await supabase.from('restaurant_offers').update({ is_active: !item.is_active }).eq('id', item.id)
    if (error) setMessage(errMsg(error)); else setMessage('تم تحديث حالة العرض.')
    void load()
  }
  const remove = async (id: string) => {
    if (!confirm('حذف هذا العرض نهائياً؟')) return
    const { error } = await supabase.from('restaurant_offers').delete().eq('id', id)
    if (error) setMessage(errMsg(error)); else setMessage('تم حذف العرض.')
    void load()
  }
  return <div className="offers-admin">
    <div className="offer-form">
      <h3>إنشاء عرض جديد</h3>
      <label>عنوان العرض</label><input maxLength={80} placeholder="مثال: وجبة عائلية بسعر مميز" value={f.title} onChange={e => setF({ ...f, title: e.target.value })} />
      <label>التفاصيل</label><textarea maxLength={500} rows={3} placeholder="اكتب تفاصيل العرض وشروطه للزبائن" value={f.description} onChange={e => setF({ ...f, description: e.target.value })} />
      <label>يبدأ في</label><input type="datetime-local" value={f.starts} onChange={e => setF({ ...f, starts: e.target.value })} />
      <label>ينتهي في</label><input type="datetime-local" value={f.ends} onChange={e => setF({ ...f, ends: e.target.value })} />
      {message && <div className="err">{message}</div>}
      <button className="cta" style={{ width: '100%' }} disabled={busy} onClick={add}>{busy ? 'جارٍ النشر…' : 'نشر العرض للزبائن'}</button>
    </div>
    <h3>العروض المنشورة والمجدولة</h3>
    {items.length === 0 && <p className="muted" style={{ padding: 16 }}>ما في عروض حالياً.</p>}
    {items.map(o => <div className="offer-manage-card" key={o.id}>
      <div className="row"><b>{o.title}</b><span className={'badge' + (o.is_active ? '' : ' off')}>{o.is_active ? 'مفعّل' : 'متوقف'}</span></div>
      {o.description && <p>{o.description}</p>}
      <small className="muted">{new Date(o.starts_at).toLocaleString()} — {new Date(o.ends_at).toLocaleString()}</small>
      <div className="acts"><button className="sm ghost" onClick={() => toggle(o)}>{o.is_active ? 'إيقاف العرض' : 'تفعيل العرض'}</button>
        <button className="sm danger" onClick={() => remove(o.id)}>حذف</button></div>
    </div>)}
  </div>
}

"""
replace_once(cashier,
"""function Drivers({ rid }: { rid: string }) {""",
offers_component + """function Drivers({ rid }: { rid: string }) {""")

replace_once(customer_css,
""",
""") if False else None
for css_path, css in [
(customer_css, """
/* Dedicated customer offers area */
.offers-section{margin:4px 0 22px;padding:14px 12px;background:#FFF0D8;border:1px solid #F3C77A;border-radius:18px}
.offers-heading{display:flex;justify-content:space-between;align-items:center;color:#8A3B08;font-size:19px;font-weight:800;margin:0 4px 10px}
.offers-heading small{font-size:12px;font-weight:600;color:#A65B19}
.offers-list{display:grid;gap:10px}
.offer-card{background:#fff;border:1px solid #F0C27A;border-radius:15px;padding:14px;box-shadow:0 3px 12px rgba(138,59,8,.08)}
.offer-card h3{margin:5px 0;color:#7C2D12;border:0;padding:0}
.offer-card p{margin:4px 0 10px;color:#5B4636}
.offer-tag{display:inline-block;background:#B45309;color:#fff;padding:2px 9px;border-radius:999px;font-size:12px;font-weight:800}
.offer-foot{display:flex;justify-content:space-between;align-items:center;gap:10px;color:#7C2D12}
.offer-cta{min-height:40px;padding:0 14px;background:#B45309;color:#fff;font-size:14px}
"""),
(cashier_css, """
/* Cashier-only offer management */
.offers-admin{padding:14px 16px}
.offer-form,.offer-manage-card{background:#fff;border:1px solid #E8C58B;border-radius:16px;padding:14px;margin-bottom:14px}
.offer-form h3,.offers-admin>h3{margin:0 0 12px;border:0;padding:0;color:#8A3B08}
.offer-manage-card p{margin:6px 0}
.offer-manage-card small{display:block;margin-top:8px}
""")
]:
    source=css_path.read_text(encoding="utf-8")
    marker = "/* Dedicated customer offers area */" if css_path==customer_css else "/* Cashier-only offer management */"
    if marker not in source:
        css_path.write_text(source.rstrip()+"\n"+css,encoding="utf-8")



replace_once(admin,
"""const TABS: [string, string][] = [['dash', 'المراقبة'], ['rests', 'المطاعم'], ['reports', 'الشكاوى'], ['blocked', 'المحظورون'], ['reviews', 'التقييمات'], ['settings', 'الإعدادات'], ['updates', 'تحديث التطبيقات']]""",
"""const TABS: [string, string][] = [['dash', 'المراقبة'], ['rests', 'المطاعم'], ['whatsapp', 'ربط واتساب'], ['reports', 'الشكاوى'], ['blocked', 'المحظورون'], ['reviews', 'التقييمات'], ['settings', 'الإعدادات'], ['updates', 'تحديث التطبيقات']]""")

replace_once(admin,
"""{tab === 'blocked' && <Blocked />}{tab === 'reviews' && <Reviews />}{tab === 'settings' && <Settings />}{tab === 'updates' && <Updates />}</div>)""",
"""{tab === 'whatsapp' && <WhatsAppPanel />}{tab === 'blocked' && <Blocked />}{tab === 'reviews' && <Reviews />}{tab === 'settings' && <Settings />}{tab === 'updates' && <Updates />}</div>)""")

replace_once(admin,
"""function Reports() {""",
"""function WhatsAppPanel() {
  const [status, setStatus] = useState<any>(null)
  const [qr, setQr] = useState('')
  const [message, setMessage] = useState('')
  const [busy, setBusy] = useState(false)
  const refresh = async () => {
    try {
      const s = await call('whatsappStatus', {})
      setStatus(s)
      if (s.qrAvailable) {
        const q = await call('whatsappQr', {})
        setQr(q.qrDataUrl || '')
      } else setQr('')
      setMessage('')
    } catch (e) { setMessage((e as Error).message || 'تعذّر الاتصال بخدمة واتساب.') }
  }
  useEffect(() => {
    void refresh()
    const timer = setInterval(() => { void refresh() }, 5000)
    return () => clearInterval(timer)
  }, [])
  const start = async () => {
    setBusy(true); setMessage('')
    try {
      await call('whatsappPairingStart', {})
      setMessage('بدأ الربط. افتح واتساب في الهاتف ثم الأجهزة المرتبطة واختر ربط جهاز.')
      await refresh()
    } catch (e) { setMessage((e as Error).message || 'تعذّر بدء الربط.') }
    finally { setBusy(false) }
  }
  const connected = status?.state === 'connected'
  return <div className="pad"><div className="card"><div className="in">
    <h3 style={{ marginTop: 0 }}>ربط رقم واتساب لإرسال رموز التحقق</h3>
    <p className="muted">استخدم رقماً مخصصاً للخدمة، وافتح واتساب على الهاتف لمسح رمز QR من الأجهزة المرتبطة.</p>
    <div className="row"><b>حالة الاتصال</b><span className={'badge' + (connected ? '' : ' off')}>{connected ? 'متصل ✓' : status?.state === 'qr_pending' ? 'بانتظار المسح' : status?.state || 'جارٍ الفحص'}</span></div>
    {status?.connectedAt && <p className="muted">اتصل منذ: {fmt(status.connectedAt)}</p>}
    {qr && <div style={{ textAlign: 'center', padding: 12 }}><img src={qr} alt="رمز QR لربط واتساب" style={{ width: 'min(320px, 100%)', height: 'auto', background: '#fff', padding: 8, borderRadius: 12 }} /><p className="muted">امسح الرمز من واتساب ← الأجهزة المرتبطة ← ربط جهاز. الرمز مؤقت ويتجدد تلقائياً.</p></div>}
    {message && <div className="err">{message}</div>}
    <div className="acts"><button className="cta" disabled={busy || connected} onClick={start}>{busy ? 'جارٍ بدء الربط…' : connected ? 'واتساب متصل' : 'بدء ربط رقم واتساب'}</button>
      <button className="ghost" onClick={() => void refresh()}>تحديث الحالة وQR</button></div>
    <p className="muted" style={{ fontSize: 12 }}>لا تضع كلمة مرور واتساب هنا. لا تشارك QR مع أي شخص؛ من يمسحه يستطيع ربط جهاز بحساب الرقم.</p>
  </div></div></div>
}

function Reports() {""")

print("restaurant offers and admin editor patch applied")
