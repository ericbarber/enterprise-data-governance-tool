# Classification Model

## Purpose

Classification is the control-routing layer for the intake workflow. It should capture enough information to decide who must review a request, what evidence must be collected, and what constraints apply before delivery work begins.

This model is not legal advice and should be reviewed with counsel, privacy, security, records management, and contracting stakeholders.

## Why The Model Is Multi-Dimensional

State privacy and breach rules are not a single uniform standard. All U.S. states have breach notification laws, and comprehensive consumer privacy obligations are a state-by-state patchwork. The intake tool therefore records jurisdictions and sensitive data categories instead of assuming one universal state-law checkbox.

CMMC Level 2 is different. It is driven by the system processing, storing, or transmitting FCI or CUI in the defense contracting context. The current CMMC Level 2 assessment baseline uses the 110 NIST SP 800-171 Revision 2 requirements.

## Captured Dimensions

The application exposes the classification catalog at:

- `GET /api/v1/classification/catalog`
- `GET /api/v1/education/content`

The current seed catalog is embedded in `crates/api/src/classification_catalog.json` and rendered dynamically by the web UI.
The current educational guidance is embedded in `crates/api/src/education_content.json`.

Data classification:

- Public.
- Internal.
- Confidential.
- Federal Contract Information.
- Controlled Unclassified Information.
- PII.
- PHI.
- Export controlled.
- State regulated.
- AI training restricted.

Jurisdiction:

- `US-ALL` when residents across multiple states or all states may be represented.
- `US-XX` state and territory codes when the population is known.

Regulatory drivers:

- CMMC Level 2.
- NIST SP 800-171.
- DFARS 252.204-7012.
- Federal CUI Program.
- State breach notification.
- State consumer privacy.
- HIPAA, GLBA, FERPA, CJIS, IRS 1075, PCI DSS, export control, and internal policy.

Sensitive data categories:

- Direct identifiers.
- Government IDs.
- Financial accounts.
- Credentials.
- Health, biometric, genetic, child, education, employment, geolocation, criminal justice, and protected-class-adjacent attributes.

CUI detail:

- CUI categories or subcategories.
- CUI specified flag.
- Contract or program context should be added in a future field.

Operational constraints:

- External sharing.
- Cross-border transfer.
- Data residency.
- Retention requirement.
- Legal hold.

## Routing Logic

Security review is required when CUI, FCI, or export-controlled information is present.

Privacy review is required when PII, PHI, state-regulated data, external sharing, or cross-border transfer is present.

AI governance review is required for ML models, AI-ready datasets, non-approved AI training use, or sensitive data such as biometric, genetic, child, or consumer profile data.

Architecture review remains required for all requests.

## Additional Considerations

Future iterations should add:

- CUI Registry-backed category selection.
- State law obligation matrix with effective dates and source citations.
- Breach notification timer/evidence module.
- Privacy impact assessment workflow.
- Data processing agreement and external sharing approval workflow.
- Records retention schedule integration.
- Dataset lineage and data minimization checks.
- AI/model risk tiering and model-card evidence.
- Control mapping exports for CMMC/NIST assessment evidence.
