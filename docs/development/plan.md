# Development Plan

## Purpose

This plan tracks the development roadmap for the DIGC Intake Tool. The goal is to grow the current foundation into a governed intake, review, evidence, and deployment platform for data pipelines, analytics, metrics, ML models, and AI-ready datasets.

The application supports compliance workflows and evidence collection, but it does not make the organization compliant by itself. CMMC, privacy, state-law, AI governance, records, security, and contracting requirements must be validated by the accountable organizational roles.

## Current Foundation

Status: implemented foundation slice.

- Rust Axum API.
- PostgreSQL persistence and migrations.
- Docker Compose development stack.
- Static web UI served by the API.
- Intake request capture for data pipelines, analytics, metrics, ML models, and AI-ready datasets.
- Governance profile capture for CUI, PII, state jurisdictions, regulatory drivers, sensitive data, CUI categories, retention, residency, and operational constraints.
- Plain-language education guide for non-technical data owners and stewards.
- Classification catalog and obligation evaluation API.
- Role-aware review decisions.
- Role-gated workflow status transitions and status history.
- Role-derived assignment queue with SLA aging indicators.
- Named queue item ownership and reassignment history.
- Clarification request and response workflow with requester queue routing.
- Request-level evidence capture with obligation and control mapping.
- Request-level compliance assurance score, confidence status, and gap analysis.
- Immutable audit events for request creation, review decisions, status transitions, assignments, clarification actions, and evidence additions.
- Terraform scaffold for AWS deployment planning.

## Phase 1: Identity And Access Control

Priority: highest.

Objective: replace development headers with real enterprise authentication and authorization.

Features:

- Microsoft Entra ID OIDC login.
- Server-side token validation.
- Session or bearer-token handling policy.
- Entra group or app-role mapping to application roles.
- Admin-configurable role mapping.
- Role-aware navigation and API authorization.
- Separation of requester, reviewer, builder, auditor, and admin access.
- Production guardrail that prevents `AUTH_MODE=development` in deployed environments.

Completion criteria:

- Users can authenticate through Entra ID.
- API rejects unauthenticated and unauthorized requests.
- Reviewer permissions are derived from configured identity claims.
- Development mode remains available only for local use.

## Phase 2: Workflow Engine

Priority: highest. Status: partially implemented.

Objective: make request movement explicit, auditable, and enforceable.

Features:

- State transition table. Implemented.
- Transition policy enforcement. Implemented for lifecycle movement into build, validation, release, resubmission, rejection, and archival.
- Assignment queues by role and request type. Implemented as role-derived queue items.
- Reviewer ownership and reassignment. Implemented for active workflow queue items.
- SLA dates and aging indicators. Implemented for review, delivery, validation, release, and resubmission work.
- Rejection and resubmission loop. Implemented as status transitions and clarification response routing.
- Clarification request workflow. Implemented for active workflow queue items.
- Approval gates before build.
- Release gate for approved reviews, high-severity assurance gaps, and mapped obligation evidence. Implemented.
- Build-ready work package generation.
- Audit events for every transition. Implemented.

Completion criteria:

- A request cannot move to build unless required reviews are complete.
- Pending work is visible by role.
- Rejections and requested changes return the request to the correct state.
- Open clarifications block forward lifecycle movement and produce requester queue work.
- Status history is visible and exportable.

## Phase 3: Evidence And Compliance Packages

Priority: high. Status: partially implemented.

Objective: turn workflow records into usable assessment and audit evidence.

Features:

- Request-level assurance score and gap analysis. Implemented.
- Evidence package export by request.
- Evidence package export by system boundary.
- Evidence package export by CMMC or NIST control family.
- Evidence package export by classification, reviewer, date range, and obligation.
- Evidence completeness checklist.
- POA&M tracking for gaps and remediation.
- Exception and risk acceptance records.
- Control mapping to CMMC Level 2 and NIST SP 800-171.
- CMMC assessment readiness dashboard.
- Annual affirmation and reassessment reminder tracking.

Completion criteria:

- Auditors can export an evidence bundle for one request.
- Security can see missing CMMC/NIST evidence.
- POA&M items have owner, due date, status, and closeout evidence.
- Control mappings remain versioned and reviewable.

## Phase 4: Obligation And Policy Knowledge Base

Priority: high.

Objective: manage compliance rules as governed, versioned content instead of hard-coded assumptions.

Features:

- Admin-managed obligation matrix.
- Effective dates and review dates for state-law and federal rules.
- Source links and accountable policy owner per rule.
- CUI Registry-backed categories and markings.
- State breach notification rule metadata.
- State consumer privacy rule metadata.
- Federal and sector drivers such as HIPAA, GLBA, FERPA, CJIS, IRS 1075, PCI DSS, export control, DFARS, and internal policy.
- Rule version history.
- Rule simulation against draft requests.
- Legal/privacy approval workflow for rule changes.

Completion criteria:

- Rule changes do not require code deployment.
- Each obligation has a source, owner, version, and last-reviewed date.
- The system records which rule version was used for each request.
- Legal/privacy/security can approve changes before use.

## Phase 5: Data Governance Catalog

Priority: high.

Objective: connect intake decisions to real data assets and ownership.

Features:

- Data source registry.
- Dataset registry.
- Data owner and data steward directory.
- Approved source-to-target lineage.
- Data quality expectations.
- Data retention and residency metadata.
- Approved storage and processing locations.
- Data sharing and downstream consumer inventory.
- Integration hooks for tools such as Alation, Bigeye, Power BI, AWS Glue, Databricks, Spark, or similar catalog platforms.

Completion criteria:

- Requesters can select known data sources instead of only typing names.
- Owners and stewards are resolved from catalog metadata.
- Lineage is attached to approved work packages.
- Quality and retention expectations are visible before build.

## Phase 6: AI And ML Governance

Priority: high.

Objective: govern AI-ready datasets, LLM retrieval, and ML model requests separately from ordinary analytics work.

Features:

- AI-ready dataset card.
- ML model card.
- RAG versus model-training approval separation.
- Training prohibition and approval records.
- Prompt, retrieval, and output logging policy.
- AI risk tiering.
- Human-review requirements.
- Model evaluation evidence.
- Sensitive-data restrictions for vector stores.
- CUI and PII handling rules for embeddings, retrieval indexes, prompts, outputs, and fine-tuning.
- NIST AI RMF-aligned review questions.

Completion criteria:

- AI-ready datasets cannot be approved without intended-use and training-position records.
- Model requests include risk tier, evaluation plan, and human oversight expectations.
- RAG use is distinguishable from model training.
- AI governance evidence is exportable.

## Phase 7: Deployment And Operations

Priority: medium-high.

Objective: support AWS and on-prem Linux deployments with repeatable operations.

Features:

- Terraform modules for VPC, subnets, security groups, RDS, ECS or EKS, S3 evidence storage, KMS, CloudWatch, WAF, and secrets.
- On-prem Linux deployment profile using Docker Compose or Kubernetes.
- TLS reverse proxy configuration.
- Backup and restore procedures.
- Database migration runbook.
- Log forwarding to organizational SIEM.
- Environment promotion path for dev, test, staging, and production.
- Container registry publishing.
- Runtime configuration documentation.

Completion criteria:

- A new environment can be provisioned from Terraform.
- On-prem Linux deployment has a documented runbook.
- Backups and restores are tested.
- Logs, metrics, and health checks are available to operators.

## Phase 8: Secure Software Development

Priority: medium-high.

Objective: make the project itself defensible under secure development expectations.

Features:

- OpenAPI documentation.
- API contract tests.
- Integration tests against PostgreSQL.
- UI smoke tests.
- Dependency scanning.
- Secret scanning.
- Container image scanning.
- SBOM generation.
- Signed images.
- Branch protection and pull request checks.
- Migration validation checks.
- OWASP ASVS-based application security checklist.
- NIST SSDF-aligned secure development process.

Completion criteria:

- CI can validate formatting, linting, tests, migrations, dependency risk, and container build.
- Each release has an SBOM and image digest.
- Security checks are documented as release evidence.

## Phase 9: Integrations And Handoff

Priority: medium.

Objective: connect approved requests to implementation systems without making the intake tool the pipeline runtime.

Features:

- External ticket creation after approval.
- Spark job or orchestration handoff metadata.
- GitHub issue or pull request handoff.
- Data catalog synchronization.
- Evidence links from implementation systems.
- BI and metrics tool registration.
- Webhook/event stream for downstream automation.

Completion criteria:

- Approved requests can create a build ticket or work item.
- Build artifacts can link back to the intake request.
- The intake app remains the governance front door, not the execution platform.

## Phase 10: Reporting And Dashboards

Priority: medium.

Objective: give leaders, reviewers, and auditors useful visibility.

Features:

- Request volume by type, status, sponsor, and classification.
- Review backlog by role.
- Aging and SLA dashboard.
- CUI/PII/state-regulated request inventory.
- Evidence completeness dashboard.
- CMMC readiness dashboard.
- AI governance dashboard.
- Exportable CSV and evidence reports.

Completion criteria:

- Review teams can manage backlog from dashboards.
- Auditors can find governed requests by classification and date.
- Leadership can see bottlenecks and risk trends.

## Cross-Cutting Requirements

These apply to all phases.

- Preserve immutable audit history.
- Avoid hard-coded legal conclusions where privacy/legal review is required.
- Keep state-law and regulatory content versioned.
- Ensure CUI and PII data minimization.
- Make every approval decision explainable.
- Keep build/runtime configuration out of source control.
- Support local Docker development and production-grade deployment paths.
- Prefer standards-based integration over vendor lock-in.

## Source Baselines To Track

Track these sources for updates as the plan evolves:

- DoD CMMC Program and Level 2 guidance.
- NIST SP 800-171 Revision 2 and Revision 3 transition guidance.
- NARA CUI Program and CUI Registry.
- NCSL state breach notification and consumer privacy resources.
- IAPP U.S. State Privacy Legislation Tracker.
- NIST AI Risk Management Framework.
- NIST Secure Software Development Framework.
- OWASP Application Security Verification Standard.
