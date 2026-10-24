# TokenLedger

> FinOps for AI startups that tracks LLM token spend per feature and per customer and connects it to gross margin, burn rate and CAC payback.

**Concepts:** `LLMs`, `Tokenization`, `Caches`, `Burn Rate`, `CAC`

TokenLedger instruments LLM calls (SDK or gateway) to attribute tokens and cost to customer, feature and plan. It joins this with billing (Stripe) and finance data to compute per-customer gross margin, AI COGS in burn and CAC payback including trial inference costs. An optimiser simulates savings from caching, prompt compression, tokenizer-efficient formats and model downgrades.

## Docs

| File | Contents |
|---|---|
| [BRAIN.md](BRAIN.md) | Concept primers, research, experiments, decision log |
| [CLAUDE.md](CLAUDE.md) | Instructions for AI coding assistants |
| [DESIGN.md](DESIGN.md) | UX flows, screens, wireframes, visual language |
| [PRD.md](PRD.md) | Problem, users, requirements, metrics, roadmap |
| [SYSTEM_ARCHITECTURE.md](SYSTEM_ARCHITECTURE.md) | Components, data flow, deployment, failure modes |
| [TECHNICAL.md](TECHNICAL.md) | Stack, data models, APIs, algorithms, setup |
