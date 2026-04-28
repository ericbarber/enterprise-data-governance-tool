create table if not exists status_transition_events (
    id uuid primary key,
    intake_request_id uuid not null references intake_requests (id) on delete cascade,
    from_status jsonb,
    to_status jsonb not null,
    transitioned_by text not null,
    actor_role text not null,
    reason text not null,
    automatic boolean not null default false,
    created_at timestamptz not null
);

create index if not exists idx_status_transition_events_request_created_at
    on status_transition_events (intake_request_id, created_at desc);

create index if not exists idx_status_transition_events_actor_created_at
    on status_transition_events (transitioned_by, created_at desc);
