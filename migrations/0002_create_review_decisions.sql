create table if not exists intake_reviews (
    id uuid primary key,
    intake_request_id uuid not null references intake_requests (id) on delete cascade,
    review_type jsonb not null,
    decision jsonb not null,
    reviewer_subject text not null,
    reviewer_role text not null,
    comment text,
    created_at timestamptz not null
);

create index if not exists idx_intake_reviews_request_created_at
    on intake_reviews (intake_request_id, created_at desc);

create index if not exists idx_intake_reviews_reviewer_created_at
    on intake_reviews (reviewer_subject, created_at desc);

