# ADR 0002: Microsoft Entra OIDC For Application SSO

## Status

Accepted.

## Context

The app must support SSO from Microsoft Entra ID for users on Windows-oriented enterprise identity infrastructure.

## Decision

Use OpenID Connect for application SSO. Use Authorization Code flow with PKCE and validate tokens server-side.

Use Entra groups or app roles to map users into application roles:

- requester
- data_owner
- data_steward
- security_officer
- privacy_reviewer
- ai_governance_reviewer
- architect
- builder
- auditor
- admin

## Consequences

OIDC is the right protocol for new application development. AWS IAM Identity Center federation with Entra remains separate and should be used for AWS workforce access, not for application user sessions.
