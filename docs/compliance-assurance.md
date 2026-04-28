# Compliance Assurance

## Purpose

The compliance assurance capability gives reviewers and auditors a defensible view of whether an intake request has enough classification, review, and evidence coverage to be treated as assessment-ready.

This is not a legal determination, CMMC certification, or proof that the organization is compliant. It is a system-generated readiness assessment based on mapped obligations, reviewer decisions, evidence records, and known governance gaps.

## Endpoint

The current implementation exposes:

- `GET /api/v1/intake-requests/{id}/assurance`

The response includes:

- Confidence status.
- Confidence score.
- Review approval coverage.
- Obligation evidence coverage.
- Evidence item counts.
- High-severity gap counts.
- Specific gaps and recommended actions.
- Obligation-level evidence coverage.

## Confidence Statuses

The system uses conservative readiness labels:

- `inputs_captured`: The request exists and has captured intake fields.
- `review_routed`: Required reviews have been derived from classification and obligation rules.
- `evidence_attached`: Evidence has been attached for mapped obligations.
- `approved_by_owner`: The data owner has approved, but not all assurance conditions are complete.
- `control_verified`: Required reviews are approved and mapped obligation evidence is complete according to the current checklist heuristic.

The UI should not say “compliant” unless an authorized external assessment or legal/security approval process has made that determination.

## Scoring Model

The initial score is a pragmatic readiness indicator:

- Input completeness: 20 points.
- Review routing: 10 points.
- Review approvals: 25 points.
- Obligation evidence coverage: 35 points.
- No high-severity gaps: 10 points.

The scoring model is intentionally simple and should be refined when the control library, POA&M model, and legal/privacy rule governance features are added.

## Gap Examples

The assurance endpoint currently raises gaps for:

- CUI flagged without CUI category or subcategory.
- PII flagged without state or territory jurisdiction.
- CUI flagged without data residency or approved processing boundary notes.
- Required review not approved.
- Matched obligation missing mapped evidence.

## Next Improvements

Future iterations should add:

- Control-level checklists for CMMC Level 2 and NIST SP 800-171.
- POA&M and risk acceptance integration.
- Evidence acceptance criteria by control.
- Reviewer attestation per evidence item.
- Exportable assurance packages.
- External assessment status.
- Legal/privacy approval status for state-law determinations.
