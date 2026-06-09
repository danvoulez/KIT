create table logline_acts (
  content_hash text primary key,

  tuple_hash text not null,
  envelope_hash text not null,

  hash_algorithm text not null default 'sha256',
  canonicalization_profile text not null,

  canonical_bytes bytea not null,
  act_json jsonb not null,
  envelope_json jsonb not null,

  received_at timestamptz not null default now(),

  who text generated always as (act_json->>'who') stored,
  did text generated always as (act_json->>'did') stored,
  "when" text generated always as (act_json->>'when') stored,
  status text generated always as (act_json->>'status') stored,

  this_json jsonb generated always as (act_json->'this') stored,
  confirmed_by_json jsonb generated always as (act_json->'confirmed_by') stored,
  if_ok_json jsonb generated always as (act_json->'if_ok') stored,
  if_doubt_json jsonb generated always as (act_json->'if_doubt') stored,
  if_not_json jsonb generated always as (act_json->'if_not') stored,

  check (content_hash <> ''),
  check (tuple_hash <> ''),
  check (envelope_hash <> ''),
  check (hash_algorithm = 'sha256')
);

create index idx_logline_acts_when on logline_acts ("when");
create index idx_logline_acts_status on logline_acts (status);
create index idx_logline_acts_did on logline_acts (did);
create index idx_logline_acts_who on logline_acts (who);
create index idx_logline_acts_act_json_gin on logline_acts using gin (act_json);

create function forbid_logline_acts_update()
returns trigger language plpgsql as $$
begin
  raise exception 'logline_acts is append-only; emit another LogLine Act';
end;
$$;

create trigger trg_forbid_logline_acts_update
before update or delete on logline_acts
for each row execute function forbid_logline_acts_update();

create table blob_objects (
  blob_hash text primary key,
  algorithm text not null default 'sha256',
  media_type text,
  size_bytes bigint not null,
  bytes bytea,
  storage_uri text,
  created_at timestamptz not null default now(),
  check (blob_hash <> ''),
  check (algorithm = 'sha256'),
  check ((bytes is not null) or (storage_uri is not null))
);
