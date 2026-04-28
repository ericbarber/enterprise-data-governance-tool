alter table intake_requests
    add column if not exists governance_profile jsonb not null default '{}'::jsonb;

create index if not exists idx_intake_requests_governance_profile
    on intake_requests using gin (governance_profile);

