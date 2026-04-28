# Terraform Scaffold

This directory is a starting point for AWS infrastructure.

The first production-ready Terraform milestone should create:

- Networking module.
- KMS keys.
- RDS PostgreSQL.
- ECS or EKS runtime.
- Application load balancer.
- S3 evidence bucket.
- Secrets Manager entries.
- CloudWatch log groups.
- AWS Config and Security Hub baselines.

Do not store production Terraform state locally. Use remote state with encryption and restricted access.

