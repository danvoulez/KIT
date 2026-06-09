create table projection_queue (
  content_hash text primary key references logline_acts(content_hash),
  queue_name text not null,
  worker_kind text not null,
  status text not null,
  not_before timestamptz,
  claimed_by text,
  claimed_at timestamptz,
  source_tuple_hash text not null,
  updated_at timestamptz not null default now()
);

create index idx_projection_queue_pick
on projection_queue (queue_name, worker_kind, status, not_before);

-- Intended worker claim pattern:
--
-- with next_work as (
--   select content_hash
--   from projection_queue
--   where status = 'queued'
--     and (not_before is null or not_before <= now())
--   order by coalesce(not_before, now()), content_hash
--   for update skip locked
--   limit 1
-- )
-- update projection_queue q
-- set status = 'claimed', claimed_by = $1, claimed_at = now(), updated_at = now()
-- from next_work
-- where q.content_hash = next_work.content_hash
-- returning q.*;
--
-- This row update is operational only. Semantic truth requires a claimed_execution Act.
