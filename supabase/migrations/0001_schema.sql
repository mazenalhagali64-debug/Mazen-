-- مطاعمنا — Schema v1 (Supabase / PostgreSQL)
-- شغّله كاملاً في SQL Editor. كل الكتابة الحساسة تمر عبر دوال RPC، والـ RLS يمنع الكتابة المباشرة.
create extension if not exists pgcrypto;

create type user_role as enum ('admin','cashier','driver','customer');
create type order_status as enum ('pending','preparing','ready','on_the_way','delivered','failed','rejected','cancelled');

-- ========== الجداول ==========
create table restaurants (
  id uuid primary key default gen_random_uuid(),
  name text not null,
  slug text unique not null,
  description text,
  phone text,
  logo_url text,
  cover_url text,
  theme jsonb not null default '{"primary":"#d9480f","radius":"md","font":"cairo"}',
  is_active boolean not null default true,   -- يتحكم فيه الأدمن (تعليق/تفعيل)
  is_open boolean not null default false,    -- يتحكم فيه الكاشير
  deleted_at timestamptz,
  prep_minutes int not null default 20,
  min_order numeric(14,2) not null default 0,
  delivery_fee numeric(14,2) not null default 0,
  rating_avg numeric(3,2) not null default 0,
  rating_count int not null default 0,
  created_at timestamptz not null default now()
);

create table profiles (
  id uuid primary key references auth.users(id) on delete cascade,
  role user_role not null default 'customer',
  restaurant_id uuid references restaurants(id),
  full_name text,
  phone text,
  is_active boolean not null default true,
  is_available boolean not null default true,  -- للسائق: متاح/مشغول
  created_at timestamptz not null default now()
);

create table menu_categories (
  id uuid primary key default gen_random_uuid(),
  restaurant_id uuid not null references restaurants(id) on delete cascade,
  name text not null,
  sort int not null default 0
);

create table menu_items (
  id uuid primary key default gen_random_uuid(),
  restaurant_id uuid not null references restaurants(id) on delete cascade,
  category_id uuid references menu_categories(id) on delete set null,
  name text not null,
  description text,
  price numeric(14,2) not null check (price >= 0),
  image_url text,
  is_available boolean not null default true,   -- "نفد الصنف"
  offer_price numeric(14,2) check (offer_price >= 0),
  sort int not null default 0,
  created_at timestamptz not null default now()
);

create table order_counters (
  restaurant_id uuid not null references restaurants(id),
  day date not null,
  last int not null default 0,
  primary key (restaurant_id, day)
);

create table orders (
  id uuid primary key default gen_random_uuid(),
  restaurant_id uuid not null references restaurants(id),
  customer_id uuid not null references auth.users(id),
  customer_name text not null,
  customer_phone text not null,
  address_text text not null,
  lat double precision not null,
  lng double precision not null,
  notes text,
  status order_status not null default 'pending',
  driver_id uuid references profiles(id),
  daily_no int not null,
  priority int not null default 0,
  subtotal numeric(14,2) not null default 0,
  delivery_fee numeric(14,2) not null default 0,
  total numeric(14,2) not null default 0,
  prep_minutes int not null default 20,
  is_first_order boolean not null default true,
  device_hash text,
  fail_reason text,
  accepted_at timestamptz,
  due_at timestamptz,
  delivered_at timestamptz,
  created_at timestamptz not null default now()
);
create index on orders (restaurant_id, status, created_at);
create index on orders (driver_id, status);
create index on orders (customer_id, created_at desc);
create index on orders (customer_phone, created_at desc);

create table order_items (
  id uuid primary key default gen_random_uuid(),
  order_id uuid not null references orders(id) on delete cascade,
  item_id uuid references menu_items(id) on delete set null,
  name_snapshot text not null,
  price_snapshot numeric(14,2) not null,   -- السعر وقت الطلب (لا يتأثر بتغيير المنيو)
  qty int not null check (qty between 1 and 20),
  note text
);
create index on order_items (order_id);

create table order_events (
  id bigint generated always as identity primary key,
  order_id uuid not null references orders(id) on delete cascade,
  from_status order_status,
  to_status order_status not null,
  actor uuid,
  note text,
  created_at timestamptz not null default now()
);
create index on order_events (order_id);

create table reviews (
  id uuid primary key default gen_random_uuid(),
  order_id uuid not null unique references orders(id),   -- تقييم واحد لكل طلب
  restaurant_id uuid not null references restaurants(id),
  customer_id uuid not null references auth.users(id),
  stars int not null check (stars between 1 and 5),
  driver_stars int check (driver_stars between 1 and 5),
  tags text[] not null default '{}',
  comment text check (char_length(comment) <= 500),
  reply text check (char_length(reply) <= 500),
  hidden boolean not null default false,
  created_at timestamptz not null default now()
);
create index on reviews (restaurant_id, created_at desc);

create table phone_reputation (
  phone text primary key,
  success int not null default 0,
  fails int not null default 0,
  trusted boolean not null default false
);

create table blocked_users (
  id uuid primary key default gen_random_uuid(),
  phone text,
  device_hash text,
  restaurant_id uuid references restaurants(id),  -- null = حظر من المنصة كلها
  reason text,
  auto boolean not null default false,
  expires_at timestamptz,                          -- null = دائم
  created_by uuid,
  created_at timestamptz not null default now(),
  check (phone is not null or device_hash is not null)
);
create index on blocked_users (phone);
create index on blocked_users (device_hash);

create table customer_reports (
  id uuid primary key default gen_random_uuid(),
  order_id uuid not null unique references orders(id),
  restaurant_id uuid not null references restaurants(id),
  phone text not null,
  reason text not null,
  note text,
  status text not null default 'open',
  created_at timestamptz not null default now()
);

create table audit_log (
  id bigint generated always as identity primary key,
  actor uuid,
  action text not null,
  target text,
  details jsonb,
  created_at timestamptz not null default now()
);

create table app_settings (
  key text primary key,
  value text not null
);
insert into app_settings values ('emergency_stop','false'),('announcement',''),('min_version','1');

-- ========== دوال مساعدة ==========
create or replace function public.auth_role() returns user_role
language sql stable security definer set search_path = public as $$
  select role from profiles where id = auth.uid() and is_active
$$;

create or replace function public.auth_restaurant() returns uuid
language sql stable security definer set search_path = public as $$
  select restaurant_id from profiles where id = auth.uid() and is_active
$$;

create or replace function public.normalize_phone(p text) returns text
language plpgsql immutable as $$
declare d text := regexp_replace(coalesce(p,''), '\D', '', 'g');
begin
  if d like '00963%' then d := '0' || substr(d, 6);
  elsif d like '963%' then d := '0' || substr(d, 4);
  elsif d like '9%' and length(d) = 9 then d := '0' || d;
  end if;
  return d;
end $$;

create or replace function public.handle_new_user() returns trigger
language plpgsql security definer set search_path = public as $$
begin
  insert into profiles (id) values (new.id) on conflict do nothing;
  return new;
end $$;
create trigger on_auth_user_created after insert on auth.users
  for each row execute function handle_new_user();

-- منع غير الأدمن من تعديل أعمدة حساسة بالمطعم
create or replace function public.guard_restaurant_update() returns trigger
language plpgsql security definer set search_path = public as $$
begin
  if auth.uid() is not null and coalesce(auth_role()::text,'') <> 'admin' then
    if new.is_active is distinct from old.is_active
       or new.deleted_at is distinct from old.deleted_at
       or new.rating_avg is distinct from old.rating_avg
       or new.rating_count is distinct from old.rating_count
       or new.slug is distinct from old.slug then
      raise exception 'FORBIDDEN_COLUMN';
    end if;
  end if;
  return new;
end $$;
create trigger trg_guard_restaurant before update on restaurants
  for each row execute function guard_restaurant_update();

-- تحديث معدل التقييم تلقائياً
create or replace function public.refresh_rating() returns trigger
language plpgsql security definer set search_path = public as $$
declare rid uuid := coalesce(new.restaurant_id, old.restaurant_id);
begin
  update restaurants r set
    rating_avg = coalesce((select round(avg(stars)::numeric, 2) from reviews where restaurant_id = rid and not hidden), 0),
    rating_count = (select count(*) from reviews where restaurant_id = rid and not hidden)
  where r.id = rid;
  return null;
end $$;
create trigger trg_rating after insert or update of stars, hidden or delete on reviews
  for each row execute function refresh_rating();

-- ========== RLS ==========
alter table restaurants enable row level security;
alter table profiles enable row level security;
alter table menu_categories enable row level security;
alter table menu_items enable row level security;
alter table order_counters enable row level security;
alter table orders enable row level security;
alter table order_items enable row level security;
alter table order_events enable row level security;
alter table reviews enable row level security;
alter table phone_reputation enable row level security;
alter table blocked_users enable row level security;
alter table customer_reports enable row level security;
alter table audit_log enable row level security;
alter table app_settings enable row level security;

-- المطاعم
create policy rest_public_read on restaurants for select to anon, authenticated
  using (is_active and deleted_at is null);
create policy rest_staff_read on restaurants for select to authenticated
  using (id = auth_restaurant());
create policy rest_cashier_update on restaurants for update to authenticated
  using (auth_role() = 'cashier' and id = auth_restaurant())
  with check (id = auth_restaurant());
create policy rest_admin_all on restaurants for all to authenticated
  using (auth_role() = 'admin') with check (auth_role() = 'admin');

-- الحسابات
create policy prof_self on profiles for select to authenticated using (id = auth.uid());
create policy prof_cashier_read_drivers on profiles for select to authenticated
  using (auth_role() = 'cashier' and restaurant_id = auth_restaurant());
create policy prof_cashier_update_drivers on profiles for update to authenticated
  using (auth_role() = 'cashier' and role = 'driver' and restaurant_id = auth_restaurant())
  with check (role = 'driver' and restaurant_id = auth_restaurant());
create policy prof_driver_availability on profiles for update to authenticated
  using (id = auth.uid() and role = 'driver') with check (id = auth.uid() and role = 'driver' and restaurant_id = auth_restaurant());
create policy prof_admin_all on profiles for all to authenticated
  using (auth_role() = 'admin') with check (auth_role() = 'admin');

-- المنيو
create policy cat_read on menu_categories for select to anon, authenticated using (
  exists (select 1 from restaurants r where r.id = restaurant_id and r.is_active and r.deleted_at is null)
  or restaurant_id = auth_restaurant() or auth_role() = 'admin');
create policy cat_write on menu_categories for all to authenticated
  using (auth_role() = 'cashier' and restaurant_id = auth_restaurant())
  with check (auth_role() = 'cashier' and restaurant_id = auth_restaurant());
create policy item_read on menu_items for select to anon, authenticated using (
  exists (select 1 from restaurants r where r.id = restaurant_id and r.is_active and r.deleted_at is null)
  or restaurant_id = auth_restaurant() or auth_role() = 'admin');
create policy item_write on menu_items for all to authenticated
  using (auth_role() = 'cashier' and restaurant_id = auth_restaurant())
  with check (auth_role() = 'cashier' and restaurant_id = auth_restaurant());

-- الطلبات: قراءة فقط. الكتابة عبر RPC حصراً
create policy orders_customer on orders for select to authenticated using (customer_id = auth.uid());
create policy orders_cashier on orders for select to authenticated
  using (auth_role() = 'cashier' and restaurant_id = auth_restaurant());
create policy orders_driver on orders for select to authenticated
  using (auth_role() = 'driver' and driver_id = auth.uid());
create policy orders_admin on orders for select to authenticated using (auth_role() = 'admin');
create policy oi_read on order_items for select to authenticated
  using (exists (select 1 from orders o where o.id = order_id));
create policy oe_read on order_events for select to authenticated
  using (exists (select 1 from orders o where o.id = order_id));

-- التقييمات
create policy rev_public on reviews for select to anon, authenticated using (not hidden);
create policy rev_admin on reviews for select to authenticated using (auth_role() = 'admin');

-- الإدارة فقط
create policy rep_admin on phone_reputation for all to authenticated
  using (auth_role() = 'admin') with check (auth_role() = 'admin');
create policy blk_admin on blocked_users for all to authenticated
  using (auth_role() = 'admin') with check (auth_role() = 'admin');
create policy rpt_admin on customer_reports for all to authenticated
  using (auth_role() = 'admin') with check (auth_role() = 'admin');
create policy rpt_cashier on customer_reports for select to authenticated
  using (auth_role() = 'cashier' and restaurant_id = auth_restaurant());
create policy audit_admin on audit_log for select to authenticated using (auth_role() = 'admin');
create policy set_read on app_settings for select to anon, authenticated using (true);
create policy set_admin on app_settings for all to authenticated
  using (auth_role() = 'admin') with check (auth_role() = 'admin');

-- ========== دوال الأعمال (RPC) ==========
create or replace function public.place_order(
  p_restaurant uuid, p_items jsonb, p_name text, p_phone text,
  p_address text, p_lat double precision, p_lng double precision,
  p_notes text default null, p_device text default null)
returns uuid language plpgsql security definer set search_path = public as $$
declare
  v_uid uuid := auth.uid();
  v_phone text := normalize_phone(p_phone);
  v_rest restaurants%rowtype;
  v_order uuid; v_no int; v_first boolean;
  v_it jsonb; v_mi menu_items%rowtype; v_qty int;
  v_sub numeric := 0; v_price numeric;
begin
  if v_uid is null then raise exception 'AUTH_REQUIRED'; end if;
  if exists (select 1 from app_settings where key = 'emergency_stop' and value = 'true') then
    raise exception 'PLATFORM_PAUSED'; end if;
  if v_phone !~ '^09[0-9]{8}$' then raise exception 'BAD_PHONE'; end if;
  if coalesce(char_length(trim(p_name)), 0) < 2 then raise exception 'BAD_NAME'; end if;
  if coalesce(char_length(trim(p_address)), 0) < 5 then raise exception 'BAD_ADDRESS'; end if;
  -- نطاق عربين التقريبي (عدّله حسب الحاجة)
  if p_lat is null or p_lng is null or p_lat < 33.50 or p_lat > 33.58 or p_lng < 36.32 or p_lng > 36.41 then
    raise exception 'OUT_OF_AREA'; end if;
  if jsonb_typeof(p_items) <> 'array' or jsonb_array_length(p_items) not between 1 and 40 then
    raise exception 'BAD_ITEMS'; end if;

  if exists (select 1 from blocked_users b
             where (b.phone = v_phone or (p_device is not null and b.device_hash = p_device))
               and (b.expires_at is null or b.expires_at > now())
               and (b.restaurant_id is null or b.restaurant_id = p_restaurant)) then
    raise exception 'BLOCKED'; end if;

  if exists (select 1 from orders where (customer_phone = v_phone or customer_id = v_uid)
             and status in ('pending','preparing','ready','on_the_way')) then
    raise exception 'ACTIVE_ORDER_EXISTS'; end if;
  if exists (select 1 from orders where customer_phone = v_phone and created_at > now() - interval '2 minutes') then
    raise exception 'TOO_FAST'; end if;

  select * into v_rest from restaurants where id = p_restaurant and is_active and deleted_at is null;
  if not found then raise exception 'RESTAURANT_UNAVAILABLE'; end if;
  if not v_rest.is_open then raise exception 'RESTAURANT_CLOSED'; end if;

  insert into order_counters (restaurant_id, day, last)
  values (p_restaurant, (now() at time zone 'Asia/Damascus')::date, 1)
  on conflict (restaurant_id, day) do update set last = order_counters.last + 1
  returning last into v_no;

  v_first := not coalesce((select trusted from phone_reputation where phone = v_phone), false);

  insert into orders (restaurant_id, customer_id, customer_name, customer_phone, address_text,
                      lat, lng, notes, daily_no, delivery_fee, prep_minutes, is_first_order, device_hash)
  values (p_restaurant, v_uid, trim(p_name), v_phone, trim(p_address), p_lat, p_lng,
          left(p_notes, 300), v_no, v_rest.delivery_fee, v_rest.prep_minutes, v_first, p_device)
  returning id into v_order;

  for v_it in select * from jsonb_array_elements(p_items) loop
    v_qty := (v_it->>'qty')::int;
    if v_qty is null or v_qty not between 1 and 20 then raise exception 'BAD_QTY'; end if;
    select * into v_mi from menu_items
      where id = (v_it->>'id')::uuid and restaurant_id = p_restaurant and is_available;
    if not found then raise exception 'ITEM_UNAVAILABLE'; end if;
    v_price := coalesce(v_mi.offer_price, v_mi.price);   -- السعر دائماً من السيرفر
    insert into order_items (order_id, item_id, name_snapshot, price_snapshot, qty, note)
    values (v_order, v_mi.id, v_mi.name, v_price, v_qty, left(v_it->>'note', 200));
    v_sub := v_sub + v_price * v_qty;
  end loop;

  if v_sub < v_rest.min_order then raise exception 'BELOW_MIN_ORDER'; end if;
  update orders set subtotal = v_sub, total = v_sub + v_rest.delivery_fee where id = v_order;
  update profiles set phone = v_phone, full_name = trim(p_name) where id = v_uid;
  insert into order_events (order_id, to_status, actor) values (v_order, 'pending', v_uid);
  return v_order;
end $$;

create or replace function public.change_order_status(
  p_order uuid, p_to order_status, p_reason text default null)
returns void language plpgsql security definer set search_path = public as $$
declare
  v_uid uuid := auth.uid(); v_role user_role := auth_role(); v_rest uuid := auth_restaurant();
  o orders%rowtype; v_ok boolean := false; v_fails int;
begin
  select * into o from orders where id = p_order for update;
  if not found then raise exception 'NOT_FOUND'; end if;

  if v_role = 'admin' then v_ok := true;
  elsif v_role = 'cashier' and o.restaurant_id = v_rest then
    v_ok := (o.status = 'pending' and p_to in ('preparing','rejected'))
         or (o.status = 'preparing' and p_to in ('ready','cancelled'))
         or (o.status = 'ready' and p_to = 'cancelled');
  elsif v_role = 'driver' and o.driver_id = v_uid then
    v_ok := (o.status = 'ready' and p_to = 'on_the_way')
         or (o.status = 'on_the_way' and p_to in ('delivered','failed'));
  elsif v_role = 'customer' and o.customer_id = v_uid then
    v_ok := (o.status = 'pending' and p_to = 'cancelled');
  end if;
  if not v_ok then raise exception 'TRANSITION_NOT_ALLOWED'; end if;
  if p_to in ('failed','rejected') and coalesce(trim(p_reason), '') = '' then
    raise exception 'REASON_REQUIRED'; end if;

  update orders set status = p_to,
    accepted_at = case when p_to = 'preparing' then now() else accepted_at end,
    due_at = case when p_to = 'preparing' then now() + make_interval(mins => prep_minutes) else due_at end,
    delivered_at = case when p_to = 'delivered' then now() else delivered_at end,
    fail_reason = case when p_to in ('failed','rejected','cancelled') then left(p_reason, 200) else fail_reason end
  where id = p_order;

  insert into order_events (order_id, from_status, to_status, actor, note)
  values (p_order, o.status, p_to, v_uid, left(p_reason, 200));

  if p_to = 'delivered' then
    insert into phone_reputation (phone, success, trusted) values (o.customer_phone, 1, true)
    on conflict (phone) do update set success = phone_reputation.success + 1, trusted = true;
  elsif p_to = 'failed' and p_reason in ('fake','no_answer') then
    insert into phone_reputation (phone, fails) values (o.customer_phone, 1)
    on conflict (phone) do update set fails = phone_reputation.fails + 1
    returning fails into v_fails;
    if v_fails >= 2 then
      insert into blocked_users (phone, reason, auto, expires_at)
      values (o.customer_phone, 'auto: repeated failed deliveries', true, now() + interval '7 days');
    end if;
  end if;
end $$;

create or replace function public.assign_driver(p_order uuid, p_driver uuid)
returns void language plpgsql security definer set search_path = public as $$
declare o orders%rowtype;
begin
  if auth_role() <> 'cashier' then raise exception 'FORBIDDEN'; end if;
  select * into o from orders where id = p_order for update;
  if not found or o.restaurant_id <> auth_restaurant() then raise exception 'NOT_FOUND'; end if;
  if o.status not in ('preparing','ready','on_the_way') then raise exception 'BAD_STATUS'; end if;
  if p_driver is not null and not exists (
      select 1 from profiles where id = p_driver and role = 'driver'
        and restaurant_id = o.restaurant_id and is_active) then
    raise exception 'DRIVER_NOT_IN_RESTAURANT'; end if;
  update orders set driver_id = p_driver where id = p_order;
  insert into order_events (order_id, from_status, to_status, actor, note)
  values (p_order, o.status, o.status, auth.uid(),
          'driver: ' || coalesce(o.driver_id::text, '-') || ' -> ' || coalesce(p_driver::text, '-'));
end $$;

create or replace function public.cashier_update_order(
  p_order uuid, p_priority int default null, p_prep_minutes int default null)
returns void language plpgsql security definer set search_path = public as $$
begin
  if auth_role() <> 'cashier' then raise exception 'FORBIDDEN'; end if;
  update orders set
    priority = coalesce(p_priority, priority),
    prep_minutes = coalesce(p_prep_minutes, prep_minutes),
    due_at = case when accepted_at is not null and p_prep_minutes is not null
                  then accepted_at + make_interval(mins => p_prep_minutes) else due_at end
  where id = p_order and restaurant_id = auth_restaurant()
    and status in ('pending','preparing','ready');
end $$;

create or replace function public.submit_review(
  p_order uuid, p_stars int, p_tags text[] default '{}',
  p_comment text default null, p_driver_stars int default null)
returns void language plpgsql security definer set search_path = public as $$
declare o orders%rowtype;
begin
  select * into o from orders where id = p_order;
  if not found or o.customer_id <> auth.uid() or o.status <> 'delivered' then
    raise exception 'NOT_ALLOWED'; end if;
  if not (p_tags <@ array['late','cold','missing','wrong','great']) then raise exception 'BAD_TAGS'; end if;
  insert into reviews (order_id, restaurant_id, customer_id, stars, driver_stars, tags, comment)
  values (p_order, o.restaurant_id, auth.uid(), p_stars, p_driver_stars, p_tags, left(p_comment, 500));
end $$;

create or replace function public.reply_review(p_review uuid, p_reply text)
returns void language plpgsql security definer set search_path = public as $$
begin
  if auth_role() <> 'cashier' then raise exception 'FORBIDDEN'; end if;
  update reviews set reply = left(p_reply, 500)
  where id = p_review and restaurant_id = auth_restaurant();
end $$;

create or replace function public.report_customer(p_order uuid, p_reason text, p_note text default null)
returns void language plpgsql security definer set search_path = public as $$
declare o orders%rowtype;
begin
  if auth_role() <> 'cashier' then raise exception 'FORBIDDEN'; end if;
  select * into o from orders where id = p_order and restaurant_id = auth_restaurant();
  if not found then raise exception 'NOT_FOUND'; end if;
  insert into customer_reports (order_id, restaurant_id, phone, reason, note)
  values (p_order, o.restaurant_id, o.customer_phone, left(p_reason, 50), left(p_note, 300))
  on conflict (order_id) do nothing;
end $$;

-- دوال الأدمن (كلها مسجلة بالـ audit_log)
create or replace function public.admin_block_user(
  p_phone text, p_device text, p_restaurant uuid, p_reason text, p_days int default null)
returns void language plpgsql security definer set search_path = public as $$
begin
  if auth_role() <> 'admin' then raise exception 'FORBIDDEN'; end if;
  insert into blocked_users (phone, device_hash, restaurant_id, reason, expires_at, created_by)
  values (normalize_phone(p_phone), p_device, p_restaurant, left(p_reason, 200),
          case when p_days is null then null else now() + make_interval(days => p_days) end, auth.uid());
  insert into audit_log (actor, action, target, details)
  values (auth.uid(), 'block_user', p_phone, jsonb_build_object('restaurant', p_restaurant, 'reason', p_reason, 'days', p_days));
end $$;

create or replace function public.admin_unblock(p_id uuid)
returns void language plpgsql security definer set search_path = public as $$
begin
  if auth_role() <> 'admin' then raise exception 'FORBIDDEN'; end if;
  delete from blocked_users where id = p_id;
  insert into audit_log (actor, action, target) values (auth.uid(), 'unblock', p_id::text);
end $$;

create or replace function public.admin_set_restaurant(p_id uuid, p_active boolean, p_deleted boolean default false)
returns void language plpgsql security definer set search_path = public as $$
begin
  if auth_role() <> 'admin' then raise exception 'FORBIDDEN'; end if;
  update restaurants set is_active = p_active,
    deleted_at = case when p_deleted then now() else null end,
    is_open = case when p_active then is_open else false end
  where id = p_id;
  insert into audit_log (actor, action, target, details)
  values (auth.uid(), 'set_restaurant', p_id::text, jsonb_build_object('active', p_active, 'deleted', p_deleted));
end $$;

create or replace function public.admin_hide_review(p_id uuid, p_hidden boolean)
returns void language plpgsql security definer set search_path = public as $$
begin
  if auth_role() <> 'admin' then raise exception 'FORBIDDEN'; end if;
  update reviews set hidden = p_hidden where id = p_id;
  insert into audit_log (actor, action, target, details)
  values (auth.uid(), 'hide_review', p_id::text, jsonb_build_object('hidden', p_hidden));
end $$;

-- صلاحيات التنفيذ: المسجلون فقط (الدخول المجهول يعتبر authenticated)
do $$ declare r record; begin
  for r in select p.oid::regprocedure as sig from pg_proc p
           join pg_namespace n on n.oid = p.pronamespace
           where n.nspname = 'public' and p.proname in (
             'place_order','change_order_status','assign_driver','cashier_update_order',
             'submit_review','reply_review','report_customer',
             'admin_block_user','admin_unblock','admin_set_restaurant','admin_hide_review')
  loop
    execute format('revoke all on function %s from public, anon', r.sig);
    execute format('grant execute on function %s to authenticated', r.sig);
  end loop;
end $$;

-- Realtime (يحترم الـ RLS)
alter publication supabase_realtime add table orders, restaurants;

-- أول أدمن: سجّل دخول مرة بحسابك ثم نفّذ (بدّل المعرّف):
-- update profiles set role = 'admin' where id = 'ضع-UUID-حسابك-هنا';
