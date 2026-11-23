-- Links images were rehosted from. One file can have several: a rehost of
-- bytes already stored is deduplicated to the existing file but still records
-- its link.
create table file_source_urls (
  file_id text not null references files(id) on delete cascade,
  url text not null,
  user_id uuid not null references users(id),
  created_at timestamptz not null default now(),
  primary key (file_id, url)
);

comment on table file_source_urls is 'Links an image was rehosted from, as the rehoster sent them (before redirects). Shown to the rehoster and admins only, as links may hold secrets';
