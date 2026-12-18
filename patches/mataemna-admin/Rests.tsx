// Mataemna restaurant onboarding component — production build source.
function Rests() {
  const [list, setList] = useState<any[]>([])
  const [message, setMessage] = useState('')
  const [busy, setBusy] = useState(false)
  const [editing, setEditing] = useState<string | null>(null)
  const [cashierEnabled, setCashierEnabled] = useState(true)
  const [waStatus, setWaStatus] = useState<any>(null)
  const [waQr, setWaQr] = useState('')
  const [waBusy, setWaBusy] = useState(false)
  const [waMessage, setWaMessage] = useState('')
  const [days, setDays] = useState<string[]>(['السبت','الأحد','الاثنين','الثلاثاء','الأربعاء','الخميس'])
  const [f, setF] = useState<any>({name:'',category:'مطاعم',description:'',phone:'',whatsapp:'',website:'',address:'',city:'',area:'',latitude:'',longitude:'',logo_url:'',cover_url:'',prep_minutes:'20',min_order:'0',delivery_fee:'0',delivery_radius_km:'5',delivery_enabled:true,pickup_enabled:false,service_zones:'',open_time:'09:00',close_time:'23:00',cashier_name:'',email:'',password:''})
  const load = async () => { const {data,error}=await supabase.from('restaurants').select('*').order('created_at',{ascending:false}); if(error) throw new Error(error.message); setList(data||[]) }
  useEffect(()=>{load().catch(e=>setMessage(e.message))},[])
  const set=(key:string,value:any)=>setF((old:any)=>({...old,[key]:value}))
  const refreshWhatsApp = async () => {setWaBusy(true);setWaMessage('');try{const result=await call('whatsappStatus');setWaStatus(result);setWaMessage('تم تحديث حالة الاتصال.')}catch(e){setWaMessage((e as Error).message||'تعذّر فحص واتساب.')}finally{setWaBusy(false)}}
  const startWhatsAppPairing = async () => {setWaBusy(true);setWaMessage('');setWaQr('');try{const result=await call('whatsappPairingStart');setWaStatus(result);setWaMessage('بدأ الاتصال. انتظر ظهور QR ثم اضغط عرض الرمز.')}catch(e){setWaMessage((e as Error).message||'تعذّر بدء الربط.')}finally{setWaBusy(false)}}
  const showWhatsAppQr = async () => {setWaBusy(true);setWaMessage('');try{const result=await call('whatsappQr');const image=result?.qrDataUrl||result?.data?.qrDataUrl;if(!image)throw new Error('لم يصل رمز QR بعد. حدّث الحالة وحاول مجددًا.');setWaQr(image);setWaMessage('امسح الرمز من واتساب على الهاتف المخصص للتجربة.')}catch(e){setWaMessage((e as Error).message||'تعذّر عرض QR.')}finally{setWaBusy(false)}}
  const reset=()=>{setF({name:'',category:'مطاعم',description:'',phone:'',whatsapp:'',website:'',address:'',city:'',area:'',latitude:'',longitude:'',logo_url:'',cover_url:'',prep_minutes:'20',min_order:'0',delivery_fee:'0',delivery_radius_km:'5',delivery_enabled:true,pickup_enabled:false,service_zones:'',open_time:'09:00',close_time:'23:00',cashier_name:'',email:'',password:''});setDays(['السبت','الأحد','الاثنين','الثلاثاء','الأربعاء','الخميس']);setCashierEnabled(true);setEditing(null)}
  const edit=(r:any)=>{const h=r.opening_hours||{};setF({...r,latitude:r.latitude??'',longitude:r.longitude??'',prep_minutes:String(r.prep_minutes??20),min_order:String(r.min_order??0),delivery_fee:String(r.delivery_fee??0),delivery_radius_km:String(r.delivery_radius_km??5),service_zones:(r.service_zones||[]).join(', '),open_time:h.open||'09:00',close_time:h.close||'23:00',cashier_name:'',email:'',password:''});setDays(Array.isArray(h.days)?h.days:['السبت','الأحد','الاثنين','الثلاثاء','الأربعاء','الخميس']);setCashierEnabled(false);setEditing(r.id);setMessage('');window.scrollTo({top:0,behavior:'smooth'})}
  const submit=async()=>{setMessage('');setBusy(true);try{if(String(f.name||'').trim().length<2)throw new Error('اكتب اسم المطعم بشكل صحيح.');if(cashierEnabled&&!editing&&(!String(f.email||'').trim()||String(f.password||'').length<8))throw new Error('لإنشاء حساب كاشير، أدخل البريد وكلمة مرور من 8 أحرف على الأقل.');if((f.latitude!==''&&f.longitude==='')||(f.latitude===''&&f.longitude!==''))throw new Error('أدخل إحداثيي الموقع معًا أو اتركهما فارغين.');const payload={name:f.name,category:f.category,description:f.description,phone:f.phone,whatsapp:f.whatsapp,website:f.website,address:f.address,city:f.city,area:f.area,latitude:f.latitude,longitude:f.longitude,logo_url:f.logo_url,cover_url:f.cover_url,prep_minutes:f.prep_minutes,min_order:f.min_order,delivery_fee:f.delivery_fee,delivery_radius_km:f.delivery_radius_km,delivery_enabled:f.delivery_enabled,pickup_enabled:f.pickup_enabled,opening_hours:{days,open:f.open_time,close:f.close_time},service_zones:String(f.service_zones||'').split(',').map((x:string)=>x.trim()).filter(Boolean),cashier_name:f.cashier_name,email:f.email,password:f.password,create_cashier:!editing&&cashierEnabled};await call(editing?'updateRestaurant':'createRestaurant',editing?{...payload,restaurant_id:editing}:payload);setMessage(editing?'تم حفظ تعديلات المطعم بنجاح ✓':'تم إنشاء المطعم بنجاح ✓');reset();await load()}catch(e){setMessage((e as Error).message||'تعذّر حفظ المطعم.')}finally{setBusy(false)}}
  const field=(label:string,key:string,type='text',placeholder='')=><label className="rf-field">{label}<input type={type} value={f[key]??''} placeholder={placeholder} onChange={e=>set(key,e.target.value)}/></label>
  const state=(r:any)=>r.deleted_at?'مخفي':r.is_active?(r.is_open?'مفتوح الآن':'مغلق مؤقتًا'):'معلّق'
  const week=['السبت','الأحد','الاثنين','الثلاثاء','الأربعاء','الخميس','الجمعة']
  return <div className="pad rf-wrap">
    <div className="rf-heading"><div><span className="rf-kicker">إدارة الشركاء</span><h2>{editing?'تعديل بيانات المطعم':'إضافة مطعم جديد'}</h2><p>أدخل بيانات المطعم مرة واحدة لتظهر بصورة صحيحة للزبائن وتكون جاهزة لاستقبال الطلبات.</p></div><span className="rf-step">{editing?'تعديل':'ملف جديد'}</span></div>
    {message&&<div className={message.includes('✓')?'rf-success':'err'}>{message}</div>}
    <div className="rf-card">
      <section className="rf-section">
        <h3>ربط واتساب التجريبي عبر QR</h3>
        <p className="rf-hint">هذا الربط تجريبي وغير رسمي وقد يعرّض الرقم للتقييد. استخدم رقم التجربة المخصص فقط، ولا تمسح الرمز من رقمك الأساسي.</p>
        <div className="rf-actions">
          <button className="cta" disabled={waBusy} onClick={startWhatsAppPairing}>{waBusy?'جارٍ التنفيذ...':'بدء الربط / توليد QR'}</button>
          <button className="ghost" disabled={waBusy} onClick={showWhatsAppQr}>عرض QR</button>
          <button className="ghost" disabled={waBusy} onClick={refreshWhatsApp}>تحديث الحالة</button>
        </div>
        {waStatus&&<p className="rf-hint">حالة واتساب: <b>{waStatus.state||'غير معروفة'}</b></p>}
        {waMessage&&<p className="rf-hint">{waMessage}</p>}
        {waQr&&<div className="rf-qr"><img src={waQr} alt="رمز ربط واتساب المؤقت" style={{width:260,maxWidth:'100%',height:'auto',background:'#fff',padding:12,borderRadius:12}}/><p className="rf-hint">الرمز مؤقت. لا تشاركه مع أي شخص.</p></div>}
      </section>
    </div>
    <div className="rf-card">
      <section className="rf-section"><h3>١. معلومات المطعم</h3><div className="rf-grid">
        {field('اسم المطعم *','name','text','مثال: مطعم الشام')}
        <label className="rf-field">التصنيف<select value={f.category} onChange={e=>set('category',e.target.value)}><option>مطاعم</option><option>وجبات سريعة</option><option>مشاوي</option><option>بيتزا</option><option>حلويات</option><option>مخبوزات</option><option>قهوة ومشروبات</option><option>بقالة</option></select></label>
        {field('رقم الهاتف','phone','tel','09xxxxxxxx')}{field('واتساب المطعم','whatsapp','tel','09xxxxxxxx')}
        <label className="rf-field rf-full">وصف مختصر<textarea rows={3} value={f.description} placeholder="نبذة عن المطعم ونوعية الأطعمة..." onChange={e=>set('description',e.target.value)}/></label>
      </div></section>
      <section className="rf-section"><h3>٢. العنوان والموقع</h3><div className="rf-grid">
        {field('المحافظة / المدينة','city','text','مثال: حلب')}{field('الحي / المنطقة','area','text','مثال: العزيزية')}
        {field('العنوان بالتفصيل','address','text','الشارع، البناء، علامة مميزة')}{field('رابط الموقع الإلكتروني','website','url','https://...')}
        {field('خط العرض (Latitude)','latitude','number','مثال: 36.2021')}{field('خط الطول (Longitude)','longitude','number','مثال: 37.1343')}
        <p className="rf-hint rf-full">إحداثيات الموقع اختيارية الآن، لكن إضافتها تساعد لاحقًا في تحديد المطعم على الخريطة وحساب نطاق التوصيل.</p>
      </div></section>
      <section className="rf-section"><h3>٣. التشغيل والتوصيل</h3><div className="rf-grid">
        {field('مدة التحضير بالدقائق','prep_minutes','number')}{field('الحد الأدنى للطلب','min_order','number')}
        {field('رسوم التوصيل','delivery_fee','number')}{field('نطاق التوصيل (كم)','delivery_radius_km','number')}
        {field('مناطق التوصيل (افصل بينها بفاصلة)','service_zones','text','مثال: العزيزية، الشهباء، الفرقان')}
        <div className="rf-field rf-full"><span>أيام العمل</span><div className="rf-days">{week.map(day=><button type="button" key={day} className={days.includes(day)?'selected':''} onClick={()=>setDays(old=>old.includes(day)?old.filter(x=>x!==day):[...old,day])}>{day}</button>)}</div></div>
        {field('يفتح الساعة','open_time','time')}{field('يغلق الساعة','close_time','time')}
        <div className="rf-toggles rf-full"><label><input type="checkbox" checked={!!f.delivery_enabled} onChange={e=>set('delivery_enabled',e.target.checked)}/> توصيل للزبائن</label><label><input type="checkbox" checked={!!f.pickup_enabled} onChange={e=>set('pickup_enabled',e.target.checked)}/> استلام من المطعم</label></div>
      </div></section>
      <section className="rf-section"><h3>٤. الهوية البصرية</h3><div className="rf-grid">{field('رابط شعار المطعم','logo_url','url','https://...')}{field('رابط صورة الغلاف','cover_url','url','https://...')}</div><p className="rf-hint">استخدم روابط صور مباشرة وآمنة تبدأ بـ https://. رفع الصور من الجهاز سيضاف ضمن خطوة إدارة الملفات.</p></section>
      {!editing&&<section className="rf-section"><h3>٥. حساب الكاشير</h3><label className="rf-check"><input type="checkbox" checked={cashierEnabled} onChange={e=>setCashierEnabled(e.target.checked)}/> إنشاء حساب كاشير لهذا المطعم الآن</label>{cashierEnabled&&<div className="rf-grid">{field('اسم الكاشير','cashier_name','text','اسم الموظف')}{field('بريد الكاشير *','email','email','cashier@example.com')}{field('كلمة مرور الكاشير *','password','password','8 أحرف على الأقل')}</div>}</section>}
      <div className="rf-actions"><button className="cta" disabled={busy} onClick={submit}>{busy?'جارٍ الحفظ...':editing?'حفظ التعديلات':'إنشاء المطعم'}</button>{editing&&<button className="ghost" disabled={busy} onClick={reset}>إلغاء التعديل</button>}</div>
    </div>
    <div className="rf-list-head"><h3>المطاعم المسجلة</h3><button className="ghost sm" onClick={()=>load().catch(e=>setMessage(e.message))}>تحديث القائمة</button></div>
    {list.length===0&&<div className="rf-empty">لا توجد مطاعم مسجلة بعد. أضف أول مطعم من النموذج أعلاه.</div>}
    {list.map(r=><div key={r.id} className="card rf-restaurant"><div className="in"><div className="row"><div><b>{r.name}</b><div className="muted">{r.category||'مطاعم'} · {[r.city,r.area].filter(Boolean).join(' — ')||'لم يحدد الموقع'}</div></div><span className="pill">{state(r)}</span></div><div className="rf-meta">{r.phone||'بدون هاتف'} · الحد الأدنى {Number(r.min_order||0)} · التوصيل {Number(r.delivery_fee||0)}</div><div className="acts"><button className="sm" onClick={()=>edit(r)}>تعديل البيانات</button>{!r.deleted_at&&(r.is_active?<button className="sm danger" onClick={async()=>{if(!confirm('تعليق المطعم؟'))return;try{await rpc('admin_set_restaurant',{p_id:r.id,p_active:false});await load()}catch(e){setMessage((e as Error).message)}}}>تعليق</button>:<button className="sm" onClick={async()=>{try{await rpc('admin_set_restaurant',{p_id:r.id,p_active:true});await load()}catch(e){setMessage((e as Error).message)}}}>تفعيل</button>)}{!r.deleted_at?<button className="sm ghost" onClick={async()=>{if(!confirm('إخفاء المطعم؟'))return;try{await rpc('admin_set_restaurant',{p_id:r.id,p_active:false,p_deleted:true});await load()}catch(e){setMessage((e as Error).message)}}}>إخفاء</button>:<button className="sm" onClick={async()=>{try{await rpc('admin_set_restaurant',{p_id:r.id,p_active:true});await load()}catch(e){setMessage((e as Error).message)}}}>استرجاع</button>}</div></div></div>)}
    <div className="rf-card rf-driver"><h3>إضافة سائق لمطعم</h3><DriverCreator list={list}/></div>
  </div>
}
function DriverCreator({list}:{list:any[]}) {
  const [g,setG]=useState({rid:'',name:'',phone:'',email:'',password:''}),[msg,setMsg]=useState(''),[busy,setBusy]=useState(false)
  const run=async()=>{setMsg('');if(!g.rid||!g.name.trim()||!g.email.trim()||g.password.length<8){setMsg('أكمل المطعم والاسم والبريد وكلمة مرور من 8 أحرف.');return}setBusy(true);try{await call('createStaff',{restaurant_id:g.rid,full_name:g.name,phone:g.phone,email:g.email,password:g.password});setG({rid:'',name:'',phone:'',email:'',password:''});setMsg('تم إنشاء حساب السائق ✓')}catch(e){setMsg((e as Error).message)}finally{setBusy(false)}}
  return <><div className="rf-grid"><label className="rf-field">المطعم<select value={g.rid} onChange={e=>setG({...g,rid:e.target.value})}><option value="">اختر المطعم</option>{list.filter(r=>!r.deleted_at).map(r=><option key={r.id} value={r.id}>{r.name}</option>)}</select></label><label className="rf-field">اسم السائق<input value={g.name} onChange={e=>setG({...g,name:e.target.value})}/></label><label className="rf-field">الهاتف<input value={g.phone} onChange={e=>setG({...g,phone:e.target.value})}/></label><label className="rf-field">البريد الإلكتروني<input type="email" value={g.email} onChange={e=>setG({...g,email:e.target.value})}/></label><label className="rf-field">كلمة المرور<input type="password" value={g.password} onChange={e=>setG({...g,password:e.target.value})}/></label></div>{msg&&<p className="rf-hint">{msg}</p>}<button disabled={busy} onClick={run}>{busy?'جارٍ الإنشاء...':'إضافة السائق'}</button></>
}
