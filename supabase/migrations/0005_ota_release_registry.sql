-- Mataemna OTA release registry and public bundle storage.
-- Only published, full-rollout releases are readable by app clients.
create table if not exists public.app_releases (
  id uuid primary key default gen_random_uuid(),
  app_key text not null check (app_key in ('customer','cashier','driver')),
  channel text not null default 'stable' check (channel in ('stable','beta')),
  version text not null,
  bundle_id text not null unique,
  native_version text not null,
  download_path text not null,
  sha256 text not null check (sha256 ~ '^[0-9a-f]{64}$'),
  signature text not null,
  release_notes text not null default '',
  rollout_percent smallint not null default 100 check (rollout_percent between 0 and 100),
  status text not null default 'draft' check (status in ('draft','published','rolled_back')),
  created_by uuid references auth.users(id) on delete set null,
  created_at timestamptz not null default now(),
  published_at timestamptz
);
create index if not exists app_releases_lookup_idx
  on public.app_releases (app_key, channel, status, published_at desc);
alter table public.app_releases enable row level security;

drop policy if exists "Published app releases are readable" on public.app_releases;
create policy "Published app releases are readable"
  on public.app_releases for select to anon, authenticated
  using (status = 'published' and rollout_percent = 100);

drop policy if exists "Admins manage app releases" on public.app_releases;
create policy "Admins manage app releases"
  on public.app_releases for all to authenticated
  using (exists (
    select 1 from public.profiles p
    where p.id = (select auth.uid()) and p.role = 'admin' and p.is_active = true
  ))
  with check (exists (
    select 1 from public.profiles p
    where p.id = (select auth.uid()) and p.role = 'admin' and p.is_active = true
  ));

grant select on public.app_releases to anon, authenticated;
grant insert, update, delete on public.app_releases to authenticated;

insert into storage.buckets (id, name, public, file_size_limit, allowed_mime_types)
values ('app-updates', 'app-updates', true, 52428800, array['application/zip','application/octet-stream'])
on conflict (id) do update set public = true, file_size_limit = 52428800,
  allowed_mime_types = array['application/zip','application/octet-stream'];

drop policy if exists "Public can download app update bundles" on storage.objects;
create policy "Public can download app update bundles"
  on storage.objects for select to anon, authenticated
  using (bucket_id = 'app-updates');

drop policy if exists "Admins upload app update bundles" on storage.objects;
create policy "Admins upload app update bundles"
  on storage.objects for insert to authenticated
  with check (
    bucket_id = 'app-updates' and exists (
      select 1 from public.profiles p
      where p.id = (select auth.uid()) and p.role = 'admin' and p.is_active = true
    )
  );

drop policy if exists "Admins update app update bundles" on storage.objects;
create policy "Admins update app update bundles"
  on storage.objects for update to authenticated
  using (
    bucket_id = 'app-updates' and exists (
      select 1 from public.profiles p
      where p.id = (select auth.uid()) and p.role = 'admin' and p.is_active = true
    )
  )
  with check (
    bucket_id = 'app-updates' and exists (
      select 1 from public.profiles p
      where p.id = (select auth.uid()) and p.role = 'admin' and p.is_active = true
    )
  );

drop policy if exists "Admins delete app update bundles" on storage.objects;
create policy "Admins delete app update bundles"
  on storage.objects for delete to authenticated
  using (
    bucket_id = 'app-updates' and exists (
      select 1 from public.profiles p
      where p.id = (select auth.uid()) and p.role = 'admin' and p.is_active = true
    )
  );
