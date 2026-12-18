-- إعداد حساب المالك الأول لمشروع مطاعمنا
-- 1) أنشئ المستخدم أولاً من Supabase Dashboard > Authentication > Users > Add user.
-- 2) استبدل البريد أدناه ببريد المالك، ثم نفّذ هذا الملف مرة واحدة من SQL Editor.
-- 3) لا تشارك كلمة المرور أو مفاتيح Supabase مع أي شخص.

do $$
declare
  owner_id uuid;
begin
  select id into owner_id
  from auth.users
  where lower(email) = lower('owner@example.com')
  limit 1;

  if owner_id is null then
    raise exception 'لم يتم العثور على حساب بهذا البريد في Authentication > Users';
  end if;

  update public.profiles
  set role = 'admin', restaurant_id = null, is_active = true
  where id = owner_id;

  if not found then
    raise exception 'لم يتم العثور على ملف profile للحساب؛ تحقق من trigger إنشاء profile';
  end if;
end $$;
