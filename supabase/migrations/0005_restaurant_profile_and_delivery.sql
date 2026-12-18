-- Restaurant profile, location, opening hours and delivery configuration.
alter table public.restaurants
  add column if not exists category text not null default 'مطاعم',
  add column if not exists address text,
  add column if not exists city text,
  add column if not exists area text,
  add column if not exists latitude double precision,
  add column if not exists longitude double precision,
  add column if not exists whatsapp text,
  add column if not exists website text,
  add column if not exists opening_hours jsonb not null default '{}'::jsonb,
  add column if not exists delivery_enabled boolean not null default true,
  add column if not exists pickup_enabled boolean not null default false,
  add column if not exists delivery_radius_km numeric(6,2) not null default 5,
  add column if not exists service_zones text[] not null default '{}'::text[];

alter table public.restaurants
  add constraint restaurants_delivery_radius_check
    check (delivery_radius_km >= 0 and delivery_radius_km <= 100),
  add constraint restaurants_latitude_check
    check (latitude is null or latitude between -90 and 90),
  add constraint restaurants_longitude_check
    check (longitude is null or longitude between -180 and 180);
