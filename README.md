# DIGC Intake Tool

DIGC Intake Tool is a governance-first web application for requesting, reviewing, and approving data pipelines, analytics, metrics, machine learning models, and AI-ready datasets.

The project is intentionally designed around regulated data intake. The first implementation slice focuses on request capture, classification, role-aware review, auditability, and deployment patterns that can support CMMC Level 2 environments.

## Current Status

This repository is at project foundation stage.

Included now:

- Rust API skeleton using Axum.
- Typed intake request model for pipelines, analytics, metrics, ML models, and AI-ready datasets.
- PostgreSQL migration for intake requests and immutable audit events.
- Plain-language education guide for acronyms, classifications, sensitive data, state-law routing, regulatory drivers, and CMMC Level 2 intake evidence.
- Docker Compose development stack.
- Terraform scaffold for AWS deployment planning.
- Architecture, governance, workflow, UI, and deployment planning docs.

## Target Capabilities

- Intake workflow for governed data and AI work requests.
- Data classification and compliance routing.
- Microsoft Entra ID SSO using OIDC for the application.
- Role-based and attribute-aware authorization.
- Audit trails suitable for assessment evidence.
- Spark ecosystem integration through orchestrators, not direct job execution from the intake app.
- AWS deployment with Terraform and containerized workloads.
- Linux server deployment option using Docker Compose or Kubernetes.

## Local Development

Prerequisites:

- Rust 1.92 or newer.
- Docker with Compose support.
- Terraform 1.11 or newer for infrastructure planning.

Start dependencies:

```bash
docker compose up postgres -d
```

Run the API locally:

```bash
cp .env.example .env
cargo run -p digc-api
```

Run the full Compose stack:

```bash
docker compose up --build
```

Health check:

```bash
curl http://localhost:8080/healthz
```

Open the local UI:

```text
http://localhost:8080
```

## Important Compliance Note

This application can support compliance workflows, evidence collection, and control enforcement, but it does not by itself make an organization compliant. CMMC Level 2 requires an organizational system boundary, documented policies, implemented controls, evidence, assessment, remediation tracking, and recurring affirmations.

Start with:

- [Architecture](docs/architecture.md)
- [Governance and Compliance](docs/governance-compliance.md)
- [Classification Model](docs/classification-model.md)
- [Compliance Assurance](docs/compliance-assurance.md)
- [Workflow](docs/workflow.md)
- [Deployment](docs/deployment.md)
- [UI Design](docs/ui-design.md)
