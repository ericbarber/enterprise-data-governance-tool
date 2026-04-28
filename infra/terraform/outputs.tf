output "account_id" {
  description = "AWS account ID resolved by the provider."
  value       = data.aws_caller_identity.current.account_id
}

output "region" {
  description = "AWS region resolved by the provider."
  value       = data.aws_region.current.name
}

output "name_prefix" {
  description = "Resource name prefix for this environment."
  value       = local.name_prefix
}

