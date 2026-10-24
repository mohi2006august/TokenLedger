# TokenLedger: Product Requirements Document

> FinOps for AI startups that tracks LLM token spend per feature and per customer and connects it to gross margin, burn rate and CAC payback.
>
> **Concepts:** `LLMs`, `Tokenization`, `Caches`, `Burn Rate`, `CAC`

## 1. Overview

TokenLedger instruments LLM calls (SDK or gateway) to attribute tokens and cost to customer, feature and plan. It joins this with billing (Stripe) and finance data to compute per-customer gross margin, AI COGS in burn and CAC payback including trial inference costs. An optimiser simulates savings from caching, prompt compression, tokenizer-efficient formats and model downgrades.

## 2. Problem Statement

AI startups' biggest variable cost is model inference, yet it shows up as one opaque provider invoice. Founders can't answer: which customers are unprofitable? What does a free-trial user cost? How does inference spend change burn and CAC payback? Would caching or a cheaper model fix it?

## 3. Target Users & Personas

| Persona | Needs |
|---|---|
| AI startup founder/CFO | Understand AI COGS and runway impact. |
| Product engineer | See the cost of each feature and prompt. |
| Pricing lead | Design plans with healthy margins. |

## 4. Goals

- Attribute ≥ 98% of LLM spend to customer + feature.
- Per-customer margin dashboard.
- Quantified savings playbook.

## 5. Non-Goals

- Full accounting.
- Being an LLM gateway (integrates with one).

## 6. User Stories

- As CFO, I see 7% of customers have negative gross margin, mostly heavy 'report generation' users.
- As founder, I see trial users cost $38 each in inference, which raises CAC to include it.
- As engineer, the optimiser says: enabling prompt caching on 'chat' saves $11k/mo; switching 'summaries' to a smaller model saves $6k/mo at -1% quality.

## 7. Functional Requirements

| ID | Priority | Feature | Description |
|---|---|---|---|
| FR-01 | P0 | Cost attribution SDK | Wrap clients; tag customer_id, feature, plan; capture usage fields incl. cached tokens. |
| FR-02 | P0 | Pricing catalog | Per-model input/output/cached-token prices with history. |
| FR-03 | P0 | Unit economics | Per-customer revenue vs inference cost → gross margin; per-feature cost. |
| FR-04 | P1 | Burn integration | AI COGS line in burn and runway projections under growth scenarios. |
| FR-05 | P1 | CAC adjustment | Trial/free-tier inference cost added to CAC; payback recomputed. |
| FR-06 | P1 | Savings optimiser | Simulate caching hit rates, prompt compression, format changes (JSON→CSV), model routing. |
| FR-07 | P2 | Pricing simulator | Test plan limits/prices against usage distribution. |

## 8. Non-Functional Requirements

- SDK overhead < 1ms; async export.
- No prompt content stored by default (only counts + tags).

## 9. Success Metrics

| Metric | Target |
|---|---|
| Spend attributed | ≥ 98% |
| Savings realised by customers | ≥ 20% of AI COGS |
| Time to margin answer | < 1 min |

## 10. Release Plan

| Phase | Scope |
|---|---|
| M1 | SDK + cost attribution + feature/customer dashboards. |
| M2 | Stripe join → margins. |
| M3 | Burn & CAC integration. |
| M4 | Optimiser + pricing simulator. |

## 11. Risks & Mitigations

| Risk | Mitigation |
|---|---|
| Missing tags | SDK enforces required tags in dev; 'untagged' bucket visible. |
| Price changes | Versioned pricing catalog. |

## 12. Open Questions

- Allocate shared costs (embeddings, evals) to customers by usage share?
