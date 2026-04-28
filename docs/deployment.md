# Deployment

## Development

Use Docker Compose for local development:

- PostgreSQL.
- API container.
- Future web UI container.

Local authentication uses `AUTH_MODE=development`, which accepts development headers. This mode must not be used in production.

Set `CORS_ALLOWED_ORIGIN` explicitly for browser-based development and deployed frontends. Do not use wildcard CORS for production environments.

## Production Auth

Use Microsoft Entra ID with OIDC Authorization Code flow and PKCE for the application.

Minimum app registration requirements:

- Web redirect URI for each environment.
- ID token issuance.
- Group or app-role claims.
- Conditional Access and MFA enforced by Entra.
- Separate app registrations for dev, test, and prod where practical.

Use AWS IAM Identity Center with Entra SAML and SCIM for AWS console/workforce access. Do not confuse this with OIDC login for the application itself.

## AWS Deployment

Recommended production shape:

- ECS Fargate or EKS.
- RDS PostgreSQL in private subnets.
- Application Load Balancer with TLS.
- WAF in front of public ingress, if public ingress is required.
- S3 for attachments and evidence.
- KMS keys for RDS, S3, logs, and secrets.
- Secrets Manager for database credentials and OIDC secrets.
- CloudTrail, AWS Config, GuardDuty, Security Hub, and centralized logging.
- VPC endpoints for AWS service access from private subnets.

Terraform state:

- Store remote state in S3.
- Use DynamoDB or OpenTofu/Terraform-compatible locking where appropriate.
- Encrypt state with KMS.
- Restrict state access because it may contain sensitive metadata.

## Linux Server Deployment

For an organization-owned Linux server:

- Use Docker Compose for a single-node deployment.
- Put the app behind Nginx, Caddy, Traefik, or an enterprise reverse proxy.
- Use TLS certificates from the enterprise PKI or ACME where allowed.
- Use Entra Application Proxy or internal DNS/VPN if the app is not internet-facing.
- Run PostgreSQL on a managed database or a separately backed-up server volume.
- Forward logs to the organization SIEM.

## Environment Promotion

Recommended environments:

- Local: developer-only.
- Dev: shared integration.
- Test: security and user acceptance testing.
- Prod: controlled production.

Promotion gates:

- Pull request review.
- Automated tests.
- Dependency scan.
- Container scan.
- Terraform plan review.
- Migration review.
- Security approval for boundary changes.
