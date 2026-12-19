#!/usr/bin/env python3
"""Apply the restaurant-offers feature to the archived Mataemna app source."""
from pathlib import Path
import sys

root = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
customer = root / "apps/customer/src/App.tsx"
customer_auth = root / "apps/customer/src/auth.ts"
cashier = root / "apps/cashier/src/App.tsx"
customer_css = root / "apps/customer/src/styles.css"
cashier_css = root / "apps/cashier/src/styles.css"

def replace_once(path: Path, old: str, new: str):
    source = path.read_text(encoding="utf-8")
    if new in source:
        return
    if old not in source:
        raise SystemExit(f"patch anchor missing in {path}: {old[:90]!r}")
    path.write_text(source.replace(old, new, 1), encoding="utf-8")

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
        <div className="offers-heading"><span>عروض مميزة</span><small>لفترة محدودة</small></div>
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

print("restaurant offers patch applied")
