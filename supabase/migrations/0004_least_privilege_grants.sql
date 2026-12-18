-- Least-privilege Data API grants. RLS remains the row-level boundary.
revoke all privileges on all tables in schema public from anon, authenticated;
revoke all privileges on all sequences in schema public from anon, authenticated;

grant usage on schema public to anon, authenticated;

-- Public catalogue and public-facing read-only data.
grant select on public.restaurants, public.menu_categories, public.menu_items, public.reviews, public.app_settings to anon, authenticated;

-- Authenticated staff/admin operations, still constrained by RLS.
grant select, update on public.restaurants to authenticated;
grant select, update on public.profiles to authenticated;
grant insert, update, delete on public.menu_categories, public.menu_items to authenticated;
grant select on public.orders, public.order_items, public.order_events, public.blocked_users, public.customer_reports, public.audit_log to authenticated;
grant update on public.customer_reports to authenticated;
grant insert, update, delete on public.app_settings to authenticated;

-- Prevent future tables/sequences created by postgres in public from inheriting broad API grants.
alter default privileges for role postgres in schema public revoke all on tables from anon, authenticated;
alter default privileges for role postgres in schema public revoke all on sequences from anon, authenticated;
