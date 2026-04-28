create table if not exists intake_requests (
    id uuid primary key,
    title text not null,
    summary text not null,
    request_kind jsonb not null,
    status jsonb not null,
    business_sponsor text not null,
    data_owner text not null,
    requested_by text not null,
    data_sources jsonb not null,
    intended_use text not null,
    classifications jsonb not null,
    contains_cui boolean not null default false,
    contains_pii boolean not null default false,
    ai_training_approved boolean not null default false,
    required_reviews jsonb not null,
    created_at timestamptz not null,
    updated_at timestamptz not null
);

create index if not exists idx_intake_requests_created_at
    on intake_requests (created_at desc);

create index if not exists idx_intake_requests_contains_cui
    on intake_requests (contains_cui)
    where contains_cui is true;

create index if not exists idx_intake_requests_contains_pii
    on intake_requests (contains_pii)
    where contains_pii is true;

create table if not exists audit_events (
    id uuid primary key,
    actor_subject text not null,
    event_type text not null,
    entity_type text not null,
    entity_id uuid not null,
    details jsonb not null,
    created_at timestamptz not null
);

create index if not exists idx_audit_events_entity
    on audit_events (entity_type, entity_id, created_at desc);

create index if not exists idx_audit_events_actor
    on audit_events (actor_subject, created_at desc);

