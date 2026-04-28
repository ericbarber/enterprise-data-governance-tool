data "aws_caller_identity" "current" {}
data "aws_region" "current" {}

locals {
  name_prefix = "${var.app_name}-${var.environment}"
}

# Foundation placeholder. The next infrastructure slice should add remote state,
# VPC, KMS, RDS, ECS/EKS, S3 evidence storage, and centralized logging modules.

