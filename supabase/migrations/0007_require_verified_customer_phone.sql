-- Require a Supabase-confirmed phone for every customer order.
-- The phone comes from auth.users, not from the untrusted checkout payload.
-- Prevent two profiles from claiming the same normalized phone.
-- Fail with an actionable diagnostic before attempting the unique index.
DO $dupe$
DECLARE
  duplicate_count bigint;
BEGIN
  SELECT count(*) INTO duplicate_count
  FROM (
    SELECT normalize_phone(phone) AS normalized_phone
    FROM public.profiles
    WHERE phone IS NOT NULL AND btrim(phone) <> ''
    GROUP BY normalize_phone(phone)
    HAVING count(*) > 1
  ) duplicates;

  IF duplicate_count > 0 THEN
    RAISE EXCEPTION 'MATAEMNA_PHONE_DUPLICATES: found % duplicated phone value(s) in public.profiles; resolve duplicates before applying migration 0007', duplicate_count
      USING ERRCODE = '23505', HINT = 'Find duplicates with: SELECT btrim(phone), count(*) FROM public.profiles WHERE phone IS NOT NULL AND btrim(phone) <> '''' GROUP BY btrim(phone) HAVING count(*) > 1;';
  END IF;
END $dupe$;

CREATE UNIQUE INDEX IF NOT EXISTS profiles_phone_unique_verified_idx
  ON public.profiles (normalize_phone(phone))
  WHERE phone IS NOT NULL AND btrim(phone) <> '';

create or replace function public.place_order(
  p_restaurant uuid, p_items jsonb, p_name text, p_phone text,
  p_address text, p_lat double precision, p_lng double precision,
  p_notes text default null, p_device text default null)
returns uuid language plpgsql security definer set search_path = public as $$
declare
  v_uid uuid := auth.uid();
  v_phone text;
  v_phone_confirmed_at timestamptz;
  v_rest restaurants%rowtype;
  v_order uuid; v_no int; v_first boolean;
  v_it jsonb; v_mi menu_items%rowtype; v_qty int;
  v_sub numeric := 0; v_price numeric;
begin
  if v_uid is null then raise exception 'AUTH_REQUIRED'; end if;

  -- Read the verified number from Supabase Auth, never from client input.
  select normalize_phone(phone), phone_confirmed_at
    into v_phone, v_phone_confirmed_at
    from auth.users where id = v_uid;
  if v_phone_confirmed_at is null or v_phone !~ '^09[0-9]{8}$' then
    raise exception 'PHONE_NOT_VERIFIED';
  end if;
  -- p_phone is retained for RPC compatibility only; it is untrusted and ignored.
  if exists (select 1 from app_settings where key = 'emergency_stop' and value = 'true') then
    raise exception 'PLATFORM_PAUSED'; end if;
  -- v_phone was normalized from the confirmed auth.users record above.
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
    v_price := coalesce(v_mi.offer_price, v_mi.price);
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


-- Shared, atomic replay protection for WhatsApp gateway requests.
CREATE SCHEMA IF NOT EXISTS private;
CREATE TABLE IF NOT EXISTS private.gateway_nonces (
  nonce text PRIMARY KEY,
  expires_at timestamptz NOT NULL,
  created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
  CONSTRAINT gateway_nonces_nonce_format CHECK (nonce ~ '^[A-Za-z0-9_-]{16,128}$')
);
REVOKE ALL ON SCHEMA private FROM PUBLIC, anon, authenticated;
REVOKE ALL ON TABLE private.gateway_nonces FROM PUBLIC, anon, authenticated;

CREATE OR REPLACE FUNCTION public.consume_gateway_nonce(p_nonce text, p_expires_at timestamptz)
RETURNS boolean
LANGUAGE plpgsql
SECURITY DEFINER
SET search_path = pg_catalog
AS $$
DECLARE
  inserted_count integer;
BEGIN
  IF p_nonce IS NULL OR p_nonce !~ '^[A-Za-z0-9_-]{16,128}$'
     OR p_expires_at IS NULL OR p_expires_at <= clock_timestamp()
     OR p_expires_at > clock_timestamp() + interval '2 minutes' THEN
    RAISE EXCEPTION 'INVALID_GATEWAY_NONCE';
  END IF;

  DELETE FROM private.gateway_nonces WHERE expires_at <= clock_timestamp();
  INSERT INTO private.gateway_nonces(nonce, expires_at)
  VALUES (p_nonce, p_expires_at)
  ON CONFLICT (nonce) DO NOTHING;
  GET DIAGNOSTICS inserted_count = ROW_COUNT;
  RETURN inserted_count = 1;
END;
$$;

REVOKE ALL ON FUNCTION public.consume_gateway_nonce(text, timestamptz) FROM PUBLIC, anon, authenticated;
GRANT EXECUTE ON FUNCTION public.consume_gateway_nonce(text, timestamptz) TO service_role;
