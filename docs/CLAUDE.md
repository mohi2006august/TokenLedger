# CLAUDE.md: TokenLedger

Guidance for Claude Code (and other AI assistants) working in this project.

## Project Summary

FinOps for AI startups that tracks LLM token spend per feature and per customer and connects it to gross margin, burn rate and CAC payback. TokenLedger instruments LLM calls (SDK or gateway) to attribute tokens and cost to customer, feature and plan. It joins this with billing (Stripe) and finance data to compute per-customer gross margin, AI COGS in burn and CAC payback including trial inference costs. An optimiser simulates savings from caching, prompt compression, tokenizer-efficient formats and model downgrades.

## Read First

- `PRD.md`: what we are building and why; requirement IDs (FR-xx) are referenced in commits.
- `SYSTEM_ARCHITECTURE.md`: components, data flow and failure modes.
- `TECHNICAL.md`: stack, data models, APIs and algorithms.
- `DESIGN.md`: UX flows, screens and visual tokens.
- `BRAIN.md`: concept primers, experiments and the decision log.

## Commands

| Command | What it does |
|---|---|
| `docker compose up` | Stack |
| `dbt build` | Marts |
| `pnpm dev` | UI |

## Code Conventions

- Money as Decimal; prices versioned with `valid_from`.
- Keep functions small and typed; no silent `except`. Log with structured fields.
- Every new feature references its FR-ID in the PR description and ships with tests.
- Secrets only come from environment variables. Never hard-code keys or commit `.env`.

## Gotchas

- Cached-token pricing differs by provider (reads cheaper, writes can be pricier).

## When Unsure

- Prefer the simplest design that satisfies the PRD; record bigger trade-offs in `BRAIN.md` → Decision Log.
- Run the eval / benchmark suite before claiming a quality or performance improvement.
- Ask before adding a new paid dependency, external service or data store.
