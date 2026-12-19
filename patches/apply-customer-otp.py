from pathlib import Path
import sys

root = Path(sys.argv[1]).resolve()

auth = root / "apps/customer/src/auth.ts"
s = auth.read_text()
if "export function toSyrianE164" not in s:
    s += """

// Phone verification is performed by Supabase Auth; never trust a phone typed into checkout.
export function toSyrianE164(input: string): string | null {
  const digits = input.replace(/\\D/g, '')
  if (/^09[0-9]{8}$/.test(digits)) return `+963${digits.slice(1)}`
  if (/^9639[0-9]{8}$/.test(digits)) return `+${digits}`
  if (/^9[0-9]{8}$/.test(digits)) return `+963${digits}`
  return null
}

export function toSyrianLocal(input: string): string {
  const digits = input.replace(/\\D/g, '')
  if (/^9639[0-9]{8}$/.test(digits)) return `0${digits.slice(3)}`
  if (/^9[0-9]{8}$/.test(digits)) return `0${digits}`
  return digits
}

export async function requestPhoneOtp(phone: string) {
  const captchaToken = await getCaptcha()
  const { error } = await supabase.auth.signInWithOtp({
    phone, options: { shouldCreateUser: true, captchaToken }
  })
  if (error) throw error
}

export async function confirmPhoneOtp(phone: string, token: string) {
  const { data, error } = await supabase.auth.verifyOtp({ phone, token, type: 'sms' })
  if (error) throw error
  if (!data.user?.phone || !data.user.phone_confirmed_at) {
    throw new Error('لم يؤكد النظام ملكية رقم الهاتف بعد.')
  }
  return data.user.phone
}
"""
auth.write_text(s)

app = root / "apps/customer/src/App.tsx"
s = app.read_text()
s = s.replace(
    "import { ensureSession } from './auth'",
    "import { ensureSession, toSyrianE164, toSyrianLocal, requestPhoneOtp, confirmPhoneOtp } from './auth'"
)
if "const [otp, setOtp]" not in s:
    s = s.replace(
        "  const [phone, setPhone] = useState(ls.get('phone'))\\n",
        "  const [phone, setPhone] = useState(ls.get('phone'))\\n"
        "  const [otp, setOtp] = useState('')\\n"
        "  const [otpSent, setOtpSent] = useState(false)\\n"
        "  const [verifiedPhone, setVerifiedPhone] = useState('')\\n"
    )s = s.replace(
    "  useEffect(() => {\n"
    "    supabase.from('menu_items').select('*').in('id', Object.keys(cart)).then(({ data }) => setItems((data as MenuItem[]) || []))\n"
    "  }, [])\n",
    "  useEffect(() => {\n"
    "    supabase.from('menu_items').select('*').in('id', Object.keys(cart)).then(({ data }) => setItems((data as MenuItem[]) || []))\n"
    "    supabase.auth.getUser().then(({ data }) => {\n"
    "      const u = data.user\n"
    "      if (u?.phone && u.phone_confirmed_at) {\n"
    "        setPhone(toSyrianLocal(u.phone))\n"
    "        setVerifiedPhone(toSyrianLocal(u.phone))\n"
    "      }\n"
    "    })\n"
    "  }, [])\n"
)
send_marker = "  const send = async () => {\n    if (!pos) return setMsg('اضغط \"حدد موقعي\" أولاً.')\n"
otp_handlers = """  const sendCode = async () => {
    setMsg('')
    const e164 = toSyrianE164(phone)
    if (!e164) return setMsg('اكتب رقم سوري صحيح مثل 09xxxxxxxx.')
    setBusy(true)
    try { await requestPhoneOtp(e164); setOtpSent(true); setVerifiedPhone(''); setMsg('أرسلنا رمز التحقق. أدخله لتأكيد رقمك.') }
    catch (e) { setMsg(errMsg(e)) }
    finally { setBusy(false) }
  }
  const verifyCode = async () => {
    setMsg('')
    const e164 = toSyrianE164(phone)
    if (!e164 || !/^\\d{6}$/.test(otp.trim())) return setMsg('أدخل رمز التحقق المكوّن من 6 أرقام.')
    setBusy(true)
    try {
      const verified = await confirmPhoneOtp(e164, otp.trim())
      const local = toSyrianLocal(verified)
      setPhone(local); setVerifiedPhone(local); setOtpSent(false); setOtp('')
      setMsg('تم تأكيد رقم الهاتف ✓')
    } catch (e) { setMsg(errMsg(e)) }
    finally { setBusy(false) }
  }
  const send = async () => {
    if (verifiedPhone !== toSyrianLocal(phone)) return setMsg('أكد رقم هاتفك برمز التحقق قبل إرسال الطلب.')
    if (!pos) return setMsg('اضغط "حدد موقعي" أولاً.')
"""
if send_marker in s:
    s = s.replace(send_marker, otp_handlers, 1)
elif "const sendCode = async ()" not in s:
    raise SystemExit("Cannot find checkout send handler; refusing partial patch")
phone_ui = """      <label>رقم الموبايل</label><input value={phone} onChange={e => setPhone(e.target.value)} inputMode="tel" placeholder="09xxxxxxxx" autoComplete="tel" />
"""
phone_ui_new = """      <label>رقم الموبايل</label><input value={phone} onChange={e => { setPhone(e.target.value); setVerifiedPhone(''); setOtpSent(false); setOtp('') }} inputMode="tel" placeholder="09xxxxxxxx" autoComplete="tel" />
      {verifiedPhone === toSyrianLocal(phone) && verifiedPhone ? <div className="note">✓ رقم الهاتف مؤكد</div> : <div className="card"><div className="in">
        {!otpSent ? <button className="ghost" style={{ width: '100%' }} disabled={busy} onClick={sendCode}>إرسال رمز التحقق</button> : <><label>رمز التحقق</label><input value={otp} onChange={e => setOtp(e.target.value.replace(/\\D/g, '').slice(0, 6))} inputMode="numeric" autoComplete="one-time-code" placeholder="••••••" /><button className="ghost" style={{ width: '100%' }} disabled={busy || otp.length !== 6} onClick={verifyCode}>تأكيد الرقم</button><button className="ghost" style={{ width: '100%', marginTop: 8 }} disabled={busy} onClick={sendCode}>إعادة إرسال الرمز</button></>}
      </div></div>}
"""
if phone_ui in s:
    s = s.replace(phone_ui, phone_ui_new, 1)
elif "onClick={sendCode}" not in s:
    raise SystemExit("Cannot find checkout phone input; refusing partial patch")
s = s.replace(
    '<button className="cta" disabled={busy || !r.is_open} onClick={send}>',
    '<button className="cta" disabled={busy || !r.is_open || verifiedPhone !== toSyrianLocal(phone)} onClick={send}>'
)
app.write_text(s)

shared = root / "packages/shared/src/index.ts"
s = shared.read_text()
s = s.replace("/// <reference types=\\\"vite/client\\\" />\\n", "")
if "PHONE_NOT_VERIFIED" not in s:
    s = s.replace(
        "  BAD_PHONE: 'اكتب رقم موبايل صحيح مثل 0933123456.',",
        "  BAD_PHONE: 'اكتب رقم موبايل صحيح مثل 0933123456.',\n"
        "  PHONE_NOT_VERIFIED: 'لازم تؤكد رقم هاتفك برسالة التحقق قبل إرسال الطلب.',\n"
        "  PHONE_MISMATCH: 'رقم الهاتف المؤكد لا يطابق الرقم المدخل. أعد التحقق.',"
    )
shared.write_text(s)

migration = root / "supabase/migrations/0007_require_verified_customer_phone.sql"
if not migration.exists():
    raise SystemExit("Missing verified-phone migration in project source")
print("Customer OTP UI and server-side verified-phone migration applied.")
