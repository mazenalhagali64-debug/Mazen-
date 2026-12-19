begin;
create extension if not exists pgtap with schema extensions;
set local search_path = public, extensions;

select plan(16);

select has_index('public', 'profiles', 'profiles_phone_unique_verified_idx',
  'profiles phone has a unique partial index');

insert into public.restaurants (id, name, slug, is_active, is_open)
values
  ('10000000-0000-4000-8000-000000000001', 'CI Restaurant One', 'ci-restaurant-one', true, true),
  ('10000000-0000-4000-8000-000000000002', 'CI Restaurant Two', 'ci-restaurant-two', true, true);

insert into auth.users (id, aud, role, email, encrypted_password, created_at, updated_at,
                        raw_app_meta_data, raw_user_meta_data, phone)
values
  ('20000000-0000-4000-8000-000000000001', 'authenticated', 'authenticated', 'ci-customer-one@example.test', '', now(), now(), '{}'::jsonb, '{}'::jsonb, '+963933000001'),
  ('20000000-0000-4000-8000-000000000002', 'authenticated', 'authenticated', 'ci-customer-two@example.test', '', now(), now(), '{}'::jsonb, '{}'::jsonb, '+963933000002'),
  ('20000000-0000-4000-8000-000000000003', 'authenticated', 'authenticated', 'ci-cashier@example.test', '', now(), now(), '{}'::jsonb, '{}'::jsonb, null),
  ('20000000-0000-4000-8000-000000000004', 'authenticated', 'authenticated', 'ci-driver@example.test', '', now(), now(), '{}'::jsonb, '{}'::jsonb, null),
  ('20000000-0000-4000-8000-000000000005', 'authenticated', 'authenticated', 'ci-admin@example.test', '', now(), now(), '{}'::jsonb, '{}'::jsonb, null);

update public.profiles set role = 'cashier', restaurant_id = '10000000-0000-4000-8000-000000000001'
where id = '20000000-0000-4000-8000-000000000003';
update public.profiles set role = 'driver', restaurant_id = '10000000-0000-4000-8000-000000000001'
where id = '20000000-0000-4000-8000-000000000004';
update public.profiles set role = 'admin'
where id = '20000000-0000-4000-8000-000000000005';

insert into public.orders (id, restaurant_id, customer_id, customer_name, customer_phone,
                           address_text, lat, lng, daily_no, driver_id)
values
  ('30000000-0000-4000-8000-000000000001', '10000000-0000-4000-8000-000000000001',
   '20000000-0000-4000-8000-000000000001', 'Customer One', '0933000001', 'Test address one', 33.54, 36.36, 1,
   '20000000-0000-4000-8000-000000000004'),
  ('30000000-0000-4000-8000-000000000002', '10000000-0000-4000-8000-000000000002',
   '20000000-0000-4000-8000-000000000002', 'Customer Two', '0933000002', 'Test address two', 33.54, 36.36, 2,
   null);

-- Customer: only their own order and own profile.
set local role authenticated;
select set_config('request.jwt.claim.sub', '20000000-0000-4000-8000-000000000001', true);
select is((select count(*) from public.orders), 1::bigint, 'customer sees only own orders');
select is((select count(*) from public.profiles), 1::bigint, 'customer sees only own profile');
select throws_ok(
  $$ select public.place_order(null, '[]'::jsonb, 'Customer One', null, 'Test address', 33.54, 36.36, null, null) $$,
  'P0001', 'PHONE_NOT_VERIFIED', 'checkout rejects an unverified auth phone'
);
reset role;

-- Cashier: sees orders and profiles only for their restaurant.
set local role authenticated;
select set_config('request.jwt.claim.sub', '20000000-0000-4000-8000-000000000003', true);
select is((select count(*) from public.orders), 1::bigint, 'cashier sees only restaurant orders');
select is((select count(*) from public.profiles), 2::bigint, 'cashier sees own restaurant staff profiles');
reset role;

-- Driver: sees only assigned orders and own profile.
set local role authenticated;
select set_config('request.jwt.claim.sub', '20000000-0000-4000-8000-000000000004', true);
select is((select count(*) from public.orders), 1::bigint, 'driver sees only assigned orders');
select is((select count(*) from public.profiles), 1::bigint, 'driver sees only own profile');
reset role;

-- Admin: sees all records.
set local role authenticated;
select set_config('request.jwt.claim.sub', '20000000-0000-4000-8000-000000000005', true);
select is((select count(*) from public.orders), 2::bigint, 'admin sees all orders');
select is((select count(*) from public.profiles), 5::bigint, 'admin sees all profiles');
reset role;

select ok((select relrowsecurity from pg_class where oid = 'public.profiles'::regclass),
  'RLS is enabled on profiles');
select ok((select relrowsecurity from pg_class where oid = 'public.orders'::regclass),
  'RLS is enabled on orders');


-- The RPC must derive the phone from the authenticated Supabase user record.
select ok(
  position('from auth.users' in lower(pg_get_functiondef('public.place_order(uuid,jsonb,text,text,text,double precision,double precision,text,text)'::regprocedure))) > 0,
  'place_order reads the verified phone from auth.users'
);

-- A duplicate normalized profile phone must fail at the database unique index.
update public.profiles set phone = '0933000001'
where id = '20000000-0000-4000-8000-000000000001';
select throws_ok(
  $$ update public.profiles set phone = '0933000001' where id = '20000000-0000-4000-8000-000000000002' $$,
  '23505',
  null,
  'duplicate profile phone is rejected'
);

-- Anonymous users have no visibility and cannot call checkout.
set local role anon;
select ok(not has_table_privilege(current_user, 'public.orders', 'select'), 'anonymous cannot select orders');
select ok(
  not has_function_privilege(
    current_user,
    'public.place_order(uuid,jsonb,text,text,text,double precision,double precision,text,text)',
    'execute'
  ),
  'anonymous cannot execute checkout RPC'
);
reset role;

select * from finish();
rollback;
