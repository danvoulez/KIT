create table projection_timeline (
  content_hash text primary key references logline_acts(content_hash),
  act_time timestamptz,
  render_order bigint generated always as identity,
  who text,
  did text,
  status text,
  summary text,
  source_tuple_hash text not null,
  updated_at timestamptz not null default now()
);

create table projection_today (
  content_hash text primary key references logline_acts(content_hash),
  bucket text not null,
  status text not null,
  due_at timestamptz,
  summary text,
  source_tuple_hash text not null,
  updated_at timestamptz not null default now()
);

create table projection_due (
  content_hash text primary key references logline_acts(content_hash),
  due_at timestamptz not null,
  due_status text not null,
  source_tuple_hash text not null,
  updated_at timestamptz not null default now()
);

create table projection_receipts (
  content_hash text primary key references logline_acts(content_hash),
  claim_hash text,
  scope text,
  closure_status text not null,
  evidence jsonb not null default '[]'::jsonb,
  source_tuple_hash text not null,
  updated_at timestamptz not null default now()
);

create table projection_ghosts (
  content_hash text primary key references logline_acts(content_hash),
  claim_hash text,
  ghost_reason text,
  missing jsonb not null default '[]'::jsonb,
  source_tuple_hash text not null,
  updated_at timestamptz not null default now()
);

create table projection_registry (
  entity_hash text primary key,
  entity_kind text not null,
  source_act_hash text not null references logline_acts(content_hash),
  current_passport jsonb not null,
  updated_at timestamptz not null default now()
);

create table projection_machines (
  machine_hash text primary key,
  source_act_hash text not null references logline_acts(content_hash),
  current_passport jsonb not null,
  health_status text,
  updated_at timestamptz not null default now()
);

create table projection_workflows (
  workflow_hash text primary key,
  source_act_hash text not null references logline_acts(content_hash),
  current_passport jsonb not null,
  composed_of jsonb not null default '[]'::jsonb,
  updated_at timestamptz not null default now()
);

create table projection_policies (
  policy_hash text primary key,
  source_act_hash text not null references logline_acts(content_hash),
  current_passport jsonb not null,
  updated_at timestamptz not null default now()
);
