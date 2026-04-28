create table if not exists workflow_clarifications (
    id uuid primary key,
    intake_request_id uuid not null references intake_requests (id) on delete cascade,
    queue_role text not null,
    queue_action text not null,
    review_type jsonb,
    question text not null,
    requested_by text not null,
    requested_role text not null,
    response text,
    response_by text,
    status jsonb not null,
    created_at timestamptz not null,
    updated_at timestamptz not null
);

create index if not exists idx_workflow_clarifications_request_status
    on workflow_clarifications (intake_request_id, status, created_at desc);

create index if not exists idx_workflow_clarifications_request_created_at
    on workflow_clarifications (intake_request_id, created_at desc);

create index if not exists idx_workflow_clarifications_requested_by
    on workflow_clarifications (requested_by, created_at desc);
