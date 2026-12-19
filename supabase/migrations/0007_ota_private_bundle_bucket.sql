-- OTA hardening: keep update ZIPs private and grant access only to active admins.
insert into storage.buckets (id, name, public, file_size_limit, allowed_mime_types)
values ('ota-bundles', 'ota-bundles', false, 52428800,
        array['application/zip','application/x-zip-compressed','application/octet-stream'])
on conflict (id) do update
set public = false,
    file_size_limit = 52428800,
    allowed_mime_types = excluded.allowed_mime_types;

update storage.buckets set public = false where id = 'app-updates';
drop policy if exists "Public can download app update bundles" on storage.objects;
drop policy if exists "Admins upload app update bundles" on storage.objects;
drop policy if exists "Admins update app update bundles" on storage.objects;
drop policy if exists "Admins delete app update bundles" on storage.objects;

drop policy if exists "OTA admins can upload bundles" on storage.objects;
create policy "OTA admins can upload bundles" on storage.objects
for insert to authenticated with check (
  bucket_id = 'ota-bundles' and exists (
    select 1 from public.profiles p
    where p.id = (select auth.uid()) and p.role = 'admin' and p.is_active = true
  )
);

drop policy if exists "OTA admins can read bundles" on storage.objects;
create policy "OTA admins can read bundles" on storage.objects
for select to authenticated using (
  bucket_id = 'ota-bundles' and exists (
    select 1 from public.profiles p
    where p.id = (select auth.uid()) and p.role = 'admin' and p.is_active = true
  )
);

drop policy if exists "OTA admins can update bundles" on storage.objects;
create policy "OTA admins can update bundles" on storage.objects
for update to authenticated using (
  bucket_id = 'ota-bundles' and exists (
    select 1 from public.profiles p
    where p.id = (select auth.uid()) and p.role = 'admin' and p.is_active = true
  )
) with check (
  bucket_id = 'ota-bundles' and exists (
    select 1 from public.profiles p
    where p.id = (select auth.uid()) and p.role = 'admin' and p.is_active = true
  )
);

drop policy if exists "OTA admins can delete bundles" on storage.objects;
create policy "OTA admins can delete bundles" on storage.objects
for delete to authenticated using (
  bucket_id = 'ota-bundles' and exists (
    select 1 from public.profiles p
    where p.id = (select auth.uid()) and p.role = 'admin' and p.is_active = true
  )
);
