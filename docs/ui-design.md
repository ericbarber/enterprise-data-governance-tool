# UI Design

## Product Experience

The UI should feel like a governed workbench, not a generic ticket form. The main user job is to understand what is being requested, why it is allowed, who approved it, and what evidence exists.

## Primary Screens

- Request dashboard: status, assigned reviewer, classification, SLA, and risk indicators.
- New request wizard: request type, data sources, classifications, intended use, AI/ML use, and required evidence.
- Request detail: summary, workflow state, required reviews, comments, evidence, audit history.
- Review queue: role-specific queue for data owners, stewards, security, privacy, AI governance, and architecture.
- Evidence view: exportable evidence bundle by request.
- Admin settings: role mapping, classification vocabulary, workflow rules, integration settings.

## Intake Wizard Sections

- Business context.
- Request type.
- Data sources.
- Data classification.
- Intended use.
- AI/ML/LLM use.
- Legal and privacy flags.
- Delivery expectations.
- Evidence attachments.

## Design Requirements

- Make classification visually prominent.
- Make CUI, PII, export-controlled, and AI-restricted flags hard to miss.
- Show why a review is required.
- Show exactly who approved each step.
- Do not hide audit history.
- Avoid free-text-only governance decisions; use structured fields plus comments.

## Accessibility

- Keyboard navigable.
- WCAG AA color contrast.
- Visible focus states.
- Clear form validation.
- Plain-language explanations for compliance prompts.

