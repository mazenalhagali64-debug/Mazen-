drop policy if exists cat_read on public.menu_categories;
create policy cat_public_read on public.menu_categories
  for select to anon, authenticated
  using (exists (
    select 1 from public.restaurants r
    where r.id = restaurant_id and r.is_active and r.deleted_at is null
  ));
create policy cat_staff_read on public.menu_categories
  for select to authenticated
  using (restaurant_id = public.auth_restaurant() or public.auth_role() = 'admin');

drop policy if exists item_read on public.menu_items;
create policy item_public_read on public.menu_items
  for select to anon, authenticated
  using (exists (
    select 1 from public.restaurants r
    where r.id = restaurant_id and r.is_active and r.deleted_at is null
  ));
create policy item_staff_read on public.menu_items
  for select to authenticated
  using (restaurant_id = public.auth_restaurant() or public.auth_role() = 'admin');

revoke all on function public.auth_role() from public, anon;
revoke all on function public.auth_restaurant() from public, anon;
grant execute on function public.auth_role() to authenticated;
grant execute on function public.auth_restaurant() to authenticated;

revoke all on function public.handle_new_user() from public, anon, authenticated;
revoke all on function public.guard_restaurant_update() from public, anon, authenticated;
revoke all on function public.refresh_rating() from public, anon, authenticated;

alter function public.normalize_phone(text) set search_path = pg_catalog;
