# Architecture

## Product Intent

DIGC Intake Tool governs the front door for data and AI work:

- Data pipelines.
- Analytics products.
- Metrics and semantic definitions.
- Machine learning models.
- AI-ready datasets for LLM and agentic use.

The application should not become the pipeline runtime. It should govern intake, approvals, evidence, and handoff into execution platforms.

## Reference Architecture

Core application:

- Web UI for requesters, reviewers, builders, and auditors.
- Rust API service for intake workflow, authorization, and audit events.
- PostgreSQL for transactional records.
- Object storage for attachments and evidence.
- OIDC integration with Microsoft Entra ID.
- Policy layer for role-based and attribute-aware authorization.
- Event publisher for orchestration handoff.

Data platform integrations:

- Spark execution through AWS EMR, EMR Serverless, AWS Glue, Databricks, or Spark on Kubernetes.
- Workflow orchestration through Dagster, Airflow, Argo Workflows, or Temporal.
- Data catalog through AWS Glue Data Catalog, Lake Formation, OpenMetadata, DataHub, or Apache Atlas.
- Data quality through Great Expectations, Soda, or Deequ.
- ML governance through MLflow, model cards, model registry approvals, and training-data lineage.

## System Boundary

For CMMC planning, treat this app as part of the controlled environment if it stores, processes, routes, or exposes metadata about CUI, FCI, PII, export-controlled data, or regulated AI datasets.

Boundary components:

- API containers.
- Frontend containers/static hosting.
- PostgreSQL.
- Object storage.
- Logs and traces.
- CI/CD pipeline.
- Container registry.
- Terraform state.
- Secrets store.
- Identity provider application registration.

## Backend Architecture

Initial backend choices:

- Rust with Axum.
- SQLx for PostgreSQL access.
- Explicit JSON APIs.
- OpenTelemetry-ready tracing.
- Entra OIDC authentication boundary.
- PostgreSQL audit-event table for immutable application audit records.

Future backend modules:

- `auth`: OIDC validation, claim mapping, role resolution.
- `workflow`: request state machine and approval policy.
- `catalog`: data source, dataset, ownership, and classification lookup.
- `evidence`: attachments, control mappings, assessment exports.
- `orchestration`: handoff to pipeline and ML workflow systems.
- `notifications`: email, Teams, and ticketing notifications.

## Deployment Architecture

Preferred AWS target:

- AWS Organizations with separate dev, test, prod, and audit/log archive accounts.
- VPC with private subnets for application and data services.
- ECS Fargate or EKS for containers.
- RDS PostgreSQL with encryption, backups, and private access.
- S3 with bucket policies, versioning, encryption, and object lock where required.
- KMS customer-managed keys.
- Secrets Manager or SSM Parameter Store.
- CloudTrail, AWS Config, Security Hub, GuardDuty, CloudWatch, and centralized logs.
- WAF and private ingress where possible.

On-prem Linux target:

- Docker Compose for small deployments.
- Kubernetes or k3s for HA deployments.
- External PostgreSQL preferred for production.
- Reverse proxy with TLS termination.
- Entra OIDC public redirect URI or internal application proxy.

