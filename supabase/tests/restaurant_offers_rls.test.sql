begin;
create extension if not exists pgtap with schema extensions;
set local search_path = public, extensions;

select plan(9);

select has_table('public', 'restaurant_offers', 'restaurant offers table exists');
select ok((select relrowsecurity from pg_class where oid = 'public.restaurant_offers'::regclass),
  'RLS is enabled for restaurant offers');

insert into public.restaurants (id, name, slug, is_active, is_open)
values
  ('41000000-0000-4000-8000-000000000001', 'Offers Restaurant One', 'offers-restaurant-one', true, true),
  ('41000000-0000-4000-8000-000000000002', 'Offers Restaurant Two', 'offers-restaurant-two', true, true);

insert into auth.users (id, aud, role, email, encrypted_password, created_at, updated_at,
                        raw_app_meta_data, raw_user_meta_data)
values
  ('42000000-0000-4000-8000-000000000001', 'authenticated', 'authenticated', 'offers-customer@example.test', '', now(), now(), '{}'::jsonb, '{}'::jsonb),
  ('42000000-0000-4000-8000-000000000002', 'authenticated', 'authenticated', 'offers-cashier@example.test', '', now(), now(), '{}'::jsonb, '{}'::jsonb),
  ('42000000-0000-4000-8000-000000000003', 'authenticated', 'authenticated', 'offers-driver@example.test', '', now(), now(), '{}'::jsonb, '{}'::jsonb),
  ('42000000-0000-4000-8000-000000000004', 'authenticated', 'authenticated', 'offers-admin@example.test', '', now(), now(), '{}'::jsonb, '{}'::jsonb);

update public.profiles set role = 'cashier', restaurant_id = '41000000-0000-4000-8000-000000000001'
where id = '42000000-0000-4000-8000-000000000002';
update public.profiles set role = 'driver', restaurant_id = '41000000-0000-4000-8000-000000000001'
where id = '42000000-0000-4000-8000-000000000003';
update public.profiles set role = 'admin'
where id = '42000000-0000-4000-8000-000000000004';

insert into public.restaurant_offers (id, restaurant_id, title, starts_at, ends_at, is_active)
values
  ('43000000-0000-4000-8000-000000000001', '41000000-0000-4000-8000-000000000001', 'Active public offer', now() - interval '1 hour', now() + interval '1 day', true),
  ('43000000-0000-4000-8000-000000000002', '41000000-0000-4000-8000-000000000001', 'Paused offer', now() - interval '1 hour', now() + interval '1 day', false),
  ('43000000-0000-4000-8000-000000000003', '41000000-0000-4000-8000-000000000001', 'Expired offer', now() - interval '2 days', now() - interval '1 day', true),
  ('43000000-0000-4000-8000-000000000004', '41000000-0000-4000-8000-000000000002', 'Other restaurant offer', now() - interval '1 hour', now() + interval '1 day', true);

-- Public customers only see active, currently valid offers from active restaurants.
set local role anon;
select is((select count(*) from public.restaurant_offers), 2::bigint,
  'anonymous customers see only active in-date offers');
reset role;

set local role authenticated;
select set_config('request.jwt.claim.sub', '42000000-0000-4000-8000-000000000001', true);
select is((select count(*) from public.restaurant_offers), 2::bigint,
  'customer sees only public active offers');
reset role;

-- Cashier sees all offers for their restaurant, including paused and expired ones.
set local role authenticated;
select set_config('request.jwt.claim.sub', '42000000-0000-4000-8000-000000000002', true);
select is((select count(*) from public.restaurant_offers where restaurant_id = '41000000-0000-4000-8000-000000000001'), 3::bigint,
  'cashier can manage all offers for own restaurant');
insert into public.restaurant_offers (restaurant_id, title, starts_at, ends_at)
values ('41000000-0000-4000-8000-000000000001', 'Cashier created offer', now(), now() + interval '1 day');
select throws_ok(
  $$ insert into public.restaurant_offers (restaurant_id, title, starts_at, ends_at)
     values ('41000000-0000-4000-8000-000000000002', 'Cross restaurant attempt', now(), now() + interval '1 day') $$,
  '42501', null, 'cashier cannot create offers for another restaurant'
);
update public.restaurant_offers set title = 'Unauthorized change'
where id = '43000000-0000-4000-8000-000000000004';
select is((select title from public.restaurant_offers where id = '43000000-0000-4000-8000-000000000004'),
  'Other restaurant offer', 'cashier cannot update another restaurant offer');
reset role;

-- Drivers cannot create offers.
set local role authenticated;
select set_config('request.jwt.claim.sub', '42000000-0000-4000-8000-000000000003', true);
select throws_ok(
  $$ insert into public.restaurant_offers (restaurant_id, title, starts_at, ends_at)
     values ('41000000-0000-4000-8000-000000000001', 'Driver attempt', now(), now() + interval '1 day') $$,
  '42501', null, 'driver cannot create offers'
);
reset role;

set local role authenticated;
select set_config('request.jwt.claim.sub', '42000000-0000-4000-8000-000000000004', true);
select is((select count(*) from public.restaurant_offers), 5::bigint,
  'admin can inspect offers across restaurants');
reset role;

select * from finish();
rollback;
