# Governance And Compliance

## Compliance Position

The app supports compliance but does not create compliance by itself. Compliance depends on organizational policies, scope, controls, evidence, implementation, assessment, and continuous operations.

For CMMC Level 2 planning:

- Current CMMC Level 2 assessments are aligned to 110 NIST SP 800-171 Revision 2 requirements.
- NIST SP 800-171 Revision 3 should be tracked for forward-looking control mapping and architecture decisions.
- The app should store evidence in a framework-neutral model that can map to CMMC, NIST 800-171, NIST 800-53, privacy regulations, state laws, and internal policies.

## Governance Roles

Initial roles:

- Requester: submits requests and responds to clarification.
- Business sponsor: owns business justification and priority.
- Data owner: approves data use and release.
- Data steward: validates definitions, quality expectations, and catalog metadata.
- Security officer: reviews CUI, FCI, export control, access, encryption, and system boundary impacts.
- Privacy reviewer: reviews PII, PHI, consent, minimization, retention, and state-law obligations.
- AI governance reviewer: reviews training approval, LLM retrieval use, model risk, and AI-ready dataset restrictions.
- Architect: reviews target architecture, integration, and production readiness.
- Builder: implements approved data, analytics, or ML work.
- Auditor: reads evidence and activity history.
- Admin: manages system configuration.

## Data Classification

Initial classification vocabulary:

- Public.
- Internal.
- Confidential.
- Federal Contract Information.
- Controlled Unclassified Information.
- Personally Identifiable Information.
- Protected Health Information.
- Export Controlled.
- State Regulated.
- AI Training Restricted.

Classification must drive:

- Required reviewers.
- Allowed storage locations.
- Encryption requirements.
- Retention requirements.
- Access-control policy.
- Logging and monitoring expectations.
- Approval evidence.
- Restrictions on AI/LLM training and inference use.

See [Classification Model](classification-model.md) for the current intake fields and routing logic.

## Required Control Themes

Access control:

- Entra ID SSO.
- MFA enforced by identity provider.
- Least privilege roles.
- Separate admin and user duties.
- Group-to-role mapping.

Audit and accountability:

- Immutable audit events for create, update, approval, rejection, access changes, exports, and evidence changes.
- Centralized log forwarding.
- Time synchronization.
- Defined log retention.

Configuration management:

- Infrastructure as code.
- Container image scanning.
- Change review through pull requests.
- Environment promotion gates.

Identification and authentication:

- OIDC for application users.
- Service identities for workloads.
- Secrets stored outside source code.

System and communications protection:

- TLS everywhere.
- Private network paths for databases.
- KMS encryption for storage.
- No public database endpoints.

Risk assessment:

- Data classification during intake.
- Impact assessment for CUI, PII, export-controlled, and AI training use.
- POA&M tracking in a future module.

Supply chain risk management:

- Dependency review.
- Container provenance.
- Signed images as a future control.
- Vendor and integration inventory.

## Evidence Strategy

Every workflow decision should produce evidence:

- Who submitted the request.
- Who approved or rejected it.
- What classifications were assigned.
- What controls were required.
- What exceptions were approved.
- What system or dataset was produced.
- What lineage, quality checks, and release gates were completed.

Evidence should be exportable by request, system boundary, control family, date range, and data classification.

The foundation evidence model stores:

- Evidence type, such as document link, system reference, control attestation, data lineage, review note, or other.
- Optional obligation ID from the obligation matrix.
- Optional control mapping, such as a CMMC or NIST SP 800-171 family.
- Title, description, link/reference, submitter, and timestamp.
- Audit event recording when evidence is added.
