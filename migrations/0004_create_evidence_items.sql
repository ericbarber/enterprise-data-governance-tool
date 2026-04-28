create table if not exists evidence_items (
    id uuid primary key,
    intake_request_id uuid not null references intake_requests (id) on delete cascade,
    obligation_id text,
    control_mapping text,
    evidence_type jsonb not null,
    title text not null,
    description text,
    uri text,
    submitted_by text not null,
    created_at timestamptz not null
);

create index if not exists idx_evidence_items_request_created_at
    on evidence_items (intake_request_id, created_at desc);

create index if not exists idx_evidence_items_obligation
    on evidence_items (obligation_id)
    where obligation_id is not null;

create index if not exists idx_evidence_items_control_mapping
    on evidence_items (control_mapping)
    where control_mapping is not null;
