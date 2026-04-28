# ADR 0001: Governance-First Intake Architecture

## Status

Accepted.

## Context

The product must support intake for data pipelines, analytics, metrics, ML models, and AI-ready datasets. It must also support governance, audit, and compliance expectations for regulated environments, including CMMC Level 2 planning.

## Decision

The intake tool will be a governance and workflow application. It will not directly execute Spark jobs or own the data platform runtime.

The app will:

- Capture structured requests.
- Derive required reviews from classification and intended use.
- Enforce role-aware workflow.
- Store audit events and evidence.
- Integrate with external catalog, orchestration, data quality, and ML governance systems.

## Consequences

This keeps the application smaller, auditable, and easier to certify. It also avoids coupling compliance workflow to one Spark execution platform.

