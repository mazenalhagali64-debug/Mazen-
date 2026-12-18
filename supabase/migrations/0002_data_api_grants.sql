grant usage on schema public to anon, authenticated;
grant select on public.restaurants, public.menu_categories, public.menu_items, public.reviews, public.app_settings to anon, authenticated;
grant select, update on public.restaurants to authenticated;
grant select, update on public.profiles to authenticated;
grant insert, update, delete on public.menu_categories, public.menu_items to authenticated;
grant select on public.orders, public.order_items, public.order_events, public.blocked_users, public.customer_reports, public.audit_log to authenticated;
grant update on public.customer_reports to authenticated;
grant insert, update, delete on public.app_settings to authenticated;
