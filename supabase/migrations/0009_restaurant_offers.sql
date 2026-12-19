-- Time-bounded restaurant offers, managed by each restaurant's cashier.
create table if not exists public.restaurant_offers (
  id uuid primary key default gen_random_uuid(),
  restaurant_id uuid not null references public.restaurants(id) on delete cascade,
  title text not null check (char_length(btrim(title)) between 2 and 80),
  description text check (description is null or char_length(description) <= 500),
  starts_at timestamptz not null default now(),
  ends_at timestamptz not null,
  is_active boolean not null default true,
  created_by uuid references auth.users(id) on delete set null,
  created_at timestamptz not null default now(),
  constraint restaurant_offers_valid_window check (ends_at > starts_at)
);

create index if not exists restaurant_offers_public_lookup_idx
  on public.restaurant_offers (is_active, starts_at, ends_at, restaurant_id);

create index if not exists restaurant_offers_restaurant_created_idx
  on public.restaurant_offers (restaurant_id, created_at desc);

alter table public.restaurant_offers enable row level security;

grant select on public.restaurant_offers to anon, authenticated;
grant insert, update, delete on public.restaurant_offers to authenticated;

drop policy if exists restaurant_offers_public_read on public.restaurant_offers;
create policy restaurant_offers_public_read
  on public.restaurant_offers for select to anon, authenticated
  using (
    is_active
    and starts_at <= now()
    and ends_at > now()
    and exists (
      select 1 from public.restaurants r
      where r.id = restaurant_id and r.is_active and r.deleted_at is null
    )
  );

drop policy if exists restaurant_offers_cashier_read on public.restaurant_offers;
create policy restaurant_offers_cashier_read
  on public.restaurant_offers for select to authenticated
  using (public.auth_role() = 'cashier' and restaurant_id = public.auth_restaurant());

drop policy if exists restaurant_offers_cashier_insert on public.restaurant_offers;
create policy restaurant_offers_cashier_insert
  on public.restaurant_offers for insert to authenticated
  with check (public.auth_role() = 'cashier' and restaurant_id = public.auth_restaurant());

drop policy if exists restaurant_offers_cashier_update on public.restaurant_offers;
create policy restaurant_offers_cashier_update
  on public.restaurant_offers for update to authenticated
  using (public.auth_role() = 'cashier' and restaurant_id = public.auth_restaurant())
  with check (public.auth_role() = 'cashier' and restaurant_id = public.auth_restaurant());

drop policy if exists restaurant_offers_cashier_delete on public.restaurant_offers;
create policy restaurant_offers_cashier_delete
  on public.restaurant_offers for delete to authenticated
  using (public.auth_role() = 'cashier' and restaurant_id = public.auth_restaurant());

drop policy if exists restaurant_offers_admin_all on public.restaurant_offers;
create policy restaurant_offers_admin_all
  on public.restaurant_offers for all to authenticated
  using (public.auth_role() = 'admin')
  with check (public.auth_role() = 'admin');
