# Workflow

## Intake Lifecycle

Initial request states:

- Submitted.
- Governance Review.
- Security Review.
- Architecture Review.
- Approved For Build.
- In Delivery.
- Validating.
- Released.
- Rejected.
- Archived.

## Standard Flow

1. Requester submits intake request.
2. System derives required reviews from request type and classification.
3. Data owner confirms ownership and allowable use.
4. Data steward validates definitions, data sources, catalog alignment, and quality expectations.
5. Security reviews CUI, FCI, export control, encryption, access, and boundary impacts when required.
6. Privacy reviews PII, PHI, consent, retention, and state obligations when required.
7. AI governance reviews training and LLM readiness when required.
8. Architect approves implementation pattern.
9. Builder receives approved work package.
10. Release evidence is attached before production release.

The current implementation supports request-level evidence records through:

- `GET /api/v1/intake-requests/{id}/evidence`
- `POST /api/v1/intake-requests/{id}/evidence`

Evidence can be mapped to an obligation ID and control mapping so future assessment exports can group artifacts by CMMC, NIST, privacy, state-law, AI governance, or internal policy requirements.

The current implementation also supports request-level workflow history and controlled status transitions through:

- `GET /api/v1/intake-requests/{id}/transitions`
- `POST /api/v1/intake-requests/{id}/transitions`
- `GET /api/v1/intake-requests/{id}/assignments`
- `POST /api/v1/intake-requests/{id}/assignments`
- `GET /api/v1/intake-requests/{id}/clarifications`
- `POST /api/v1/intake-requests/{id}/clarifications`
- `POST /api/v1/intake-requests/{id}/clarifications/{clarification_id}/response`
- `GET /api/v1/workflow/queue`

Every transition records the prior status, new status, actor, actor role, reason, whether the transition was automatic, and timestamp. Initial routing and review-derived status changes are recorded automatically. Manual movement into build, validation, release, resubmission, rejection, and archival is role-gated by the API.

The workflow queue is derived from the request status, required reviews, latest review decisions, and transition state. It returns role-specific queue items with an action, due date, age in hours, and SLA status of `on_track`, `due_soon`, or `overdue`. Admins and auditors can see the full queue; other users see queue items matching their application roles.

Workflow assignments add a named owner to an active queue item without changing the role-based routing rule. Assignment records include the queue role, queue action, optional pending review, assignee subject, optional assignee email, assigning actor, note, active flag, and timestamps. Reassignment deactivates the previous active assignment for the same request and queue scope, then creates a new active assignment so assignment history remains reviewable.

Clarification requests let reviewers ask for missing facts or evidence without rejecting the intake. A clarification can only be opened against an active workflow queue item held by the actor's role or by an admin. Open clarifications create a requester queue item named `answer_clarification`, reduce assurance confidence, and block forward movement into build, delivery validation, or release until answered. Responses resolve the clarification and record an audit event.

## Workflow Rules

Security review required when:

- Request contains CUI.
- Request contains FCI.
- Request is export controlled.
- Request changes system boundary or external sharing.

Privacy review required when:

- Request contains PII.
- Request contains PHI.
- Request is subject to state privacy laws.
- Request proposes new retention or sharing behavior.

AI governance review required when:

- Request produces an AI-ready dataset.
- Request produces an ML model.
- Request uses data for model training.
- Request uses LLM inference over governed data.
- Data is marked AI training restricted.

Architecture review required for all requests before build.

## Transition Rules

- Review decisions automatically move requests through review states when the request is still in a review-managed status.
- A request cannot move to `approved_for_build` or `in_delivery` until all required reviews are approved.
- `approved_for_build` can move to `in_delivery` by a builder, architect, or admin.
- `in_delivery` can move to `validating` by a builder, architect, or admin.
- `validating` can move to `released` by an architect, security officer, or admin.
- Release is blocked when required reviews are incomplete, high-severity assurance gaps remain, or mapped obligation evidence is incomplete.
- Forward movement into build, delivery validation, and release is blocked while clarification requests remain open.
- `rejected` can move back to `governance_review` by a requester, data owner, data steward, or admin.
- `released` and `rejected` requests can be archived by an admin.
- Archived requests cannot be transitioned.
- Review queue items use a 48-hour SLA for data owner, data steward, and architecture reviews.
- Security, privacy, and AI governance reviews use a 72-hour SLA.
- Approved build handoff uses a 24-hour SLA, delivery validation handoff uses a 120-hour SLA, and release checks use a 72-hour SLA.
- Assignments are only accepted when the requested queue role, action, and optional review type match an active workflow queue item.
- Admins can assign any queue item. Non-admin users can assign work only for a queue role they hold.
- Clarifications can be requested only for active queue scopes, and they cannot be opened recursively against `answer_clarification` queue items.
- Requesters, data owners, data stewards, and admins can respond to open clarifications.

## Remaining State Machine Requirements

The current API records initial status, required reviews, reviewer decisions, clarification requests and responses, request evidence, and status transition history. Future implementation steps should add:

- External ticket synchronization.
