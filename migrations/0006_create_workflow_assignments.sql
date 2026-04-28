create table if not exists workflow_assignments (
    id uuid primary key,
    intake_request_id uuid not null references intake_requests (id) on delete cascade,
    queue_role text not null,
    queue_action text not null,
    review_type jsonb,
    assignee_subject text not null,
    assignee_email text,
    assigned_by text not null,
    note text,
    active boolean not null default true,
    created_at timestamptz not null,
    updated_at timestamptz not null
);

create index if not exists idx_workflow_assignments_request_active
    on workflow_assignments (intake_request_id, active, updated_at desc);

create index if not exists idx_workflow_assignments_scope_active
    on workflow_assignments (intake_request_id, queue_role, queue_action, active);

create index if not exists idx_workflow_assignments_assignee_active
    on workflow_assignments (assignee_subject, active, updated_at desc);
