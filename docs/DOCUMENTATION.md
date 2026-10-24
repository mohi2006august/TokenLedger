# TokenLedger: Consolidated Documentation

> This document unifies all system specifications, product requirements, technical designs, visual guidelines, and architectural blueprints for the TokenLedger platform.

## Table of Contents

- [1. Product Requirements Document (PRD.md)](#1-product-requirements-document)
- [2. System Architecture (SYSTEM_ARCHITECTURE.md)](#2-system-architecture)
- [3. Technical Specification (TECHNICAL.md)](#3-technical-specification)
- [4. Design Document (DESIGN.md)](#4-design-document)
- [5. Concept Primers & Brain (BRAIN.md)](#5-concept-primers--brain)
- [6. AI Assistant Instructions (CLAUDE.md)](#6-claude-and-ai-instructions)

---



# Document: PRD.md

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


---


# Document: SYSTEM_ARCHITECTURE.md

# TokenLedger: System Architecture

> FinOps for AI startups that tracks LLM token spend per feature and per customer and connects it to gross margin, burn rate and CAC payback.
>
> **Concepts:** `LLMs`, `Tokenization`, `Caches`, `Burn Rate`, `CAC`

## 1. High-Level View

SDKs or gateway emit usage events to an ingest API → event store. A pricing engine converts tokens to cost. Joins with Stripe and finance data build unit-economics marts. The optimiser replays usage under hypothetical policies.

```mermaid
flowchart LR
  APP[App + SDK] --> ING[Ingest API]
  GW[LLM Gateway] --> ING
  ING --> EVT[(Usage Events ClickHouse)]
  PRICE[Pricing Catalog] --> COST[Cost Engine]
  EVT --> COST --> MART[(Unit Economics Marts)]
  STRIPE[Stripe] --> MART
  FIN[Burn/Finance Data] --> MART
  CRM[Acquisition Data] --> MART
  MART --> DASH[Dashboards]
  EVT --> OPT[Savings Optimiser<br/>cache · tokens · routing sims]
  OPT --> DASH
```

## 2. Components

| Component | Responsibility |
|---|---|
| SDK | Wrappers for Anthropic/OpenAI/etc.; context-var tagging. |
| Cost engine | tokens × versioned price; cached-token discounts. |
| Marts | customer_month, feature_month, cohort_cac. |
| Optimiser | Replay usage with modified policies to estimate savings. |
| Tokenizer analyser | Samples payload formats for token-efficiency suggestions (opt-in). |

## 3. Request / Data Flow

1. LLM call → SDK records usage (input, output, cache read/write tokens) + tags.
2. Events batched to ingest.
3. Hourly cost computation; nightly join with Stripe/finance.
4. Dashboards show margins; optimiser suggests savings.

## 4. Data Stores

| Store | Holds | Why |
|---|---|---|
| ClickHouse | Usage events | Volume. |
| Postgres | Customers, pricing, config | OLTP. |

## 5. Deployment Topology

- SaaS + self-hosted option (Docker).

## 6. Scaling Strategy

- Event batching; ClickHouse materialised views.

## 7. Security & Privacy

- Only metadata by default; optional sampled payloads encrypted and TTL'd.

## 8. Observability

- Ingest lag, untagged share, cost anomalies.

## 9. Failure Modes

| Failure | Detection | Response |
|---|---|---|
| SDK export fails | Buffer overflow metric | Drop oldest with counter; never block app. |


---


# Document: TECHNICAL.md

# TokenLedger: Technical Specification

> FinOps for AI startups that tracks LLM token spend per feature and per customer and connects it to gross margin, burn rate and CAC payback.
>
> **Concepts:** `LLMs`, `Tokenization`, `Caches`, `Burn Rate`, `CAC`

## 1. Tech Stack

| Layer | Choice | Why |
|---|---|---|
| SDK | Python/TS | Coverage. |
| Store | ClickHouse + Postgres | Analytics + OLTP. |
| Pipelines | dbt | Marts. |
| UI | Next.js | Dashboards. |

## 2. Repository Layout

```text
tokenledger/
├── sdk-python/  sdk-ts/
├── ingest/
├── pricing/catalog.yaml
├── dbt/          # customer_margin, feature_cost, cac_adjusted
├── optimizer/    # cache_sim.py, routing_sim.py, format_sim.py
└── web/
```

## 3. Data Models

```python
class UsageEvent(BaseModel):
    ts: datetime
    provider: str
    model: str
    customer_id: str
    feature: str
    plan: str
    input_tokens: int
    output_tokens: int
    cache_read_tokens: int = 0
    cache_write_tokens: int = 0
    latency_ms: int

class CustomerMonth(BaseModel):
    customer_id: str
    month: date
    revenue: Decimal
    inference_cost: Decimal
    gross_margin_pct: float
```

## 4. API Surface

| Method | Endpoint / Tool | Purpose |
|---|---|---|
| py | with tokenledger.tag(customer_id=..., feature=...): | Context tagging. |
| POST | /v1/events | Batch ingest. |
| GET | /v1/margins?by=customer | Margins. |
| POST | /v1/optimizer/simulate | Savings simulation. |

## 5. Core Algorithms

### Cost

`cost = in·p_in + out·p_out + cache_read·p_cr + cache_write·p_cw` using the price version valid at event time.

### AI-adjusted CAC

`CAC_adj = (S&M spend + Σ trial/free inference cost of cohort) / new paying customers`. Payback uses gross margin net of inference.

### Cache savings sim

Group requests by scope + normalised prompt; estimate L1 hit rate from exact repeats and L2 from embedding clusters above τ; price the saved tokens.

## 6. Configuration

| Variable | Purpose |
|---|---|
| TOKENLEDGER_API_KEY | Ingest auth |
| STRIPE_KEY | Revenue join |
| CLICKHOUSE_URL | Events |

## 7. Testing Strategy

- Cost engine vs provider invoices (reconciliation within 1%).
- SDK never raises into app code.

## 8. Performance Budgets

- SDK overhead < 1ms.
- Dashboard < 2s.

## 9. Local Setup

```bash
docker compose up
dbt build
pnpm dev
```


---


# Document: DESIGN.md

# TokenLedger: Design Document

> FinOps for AI startups that tracks LLM token spend per feature and per customer and connects it to gross margin, burn rate and CAC payback.
>
> **Concepts:** `LLMs`, `Tokenization`, `Caches`, `Burn Rate`, `CAC`

## 1. Design Principles

- Money in, money out, per customer: always one click away.
- Recommendations quantified in $ and quality risk.

## 2. Key User Flows

### Find unprofitable customers

1. Open margins.
2. Sort by margin.
3. Drill into features driving cost.
4. Apply plan limit or optimisation.

## 3. Screens & Surfaces

| Screen | What it shows / does |
|---|---|
| Unit economics | Margin distribution, AI COGS % revenue. |
| Features | Cost per feature/request. |
| Burn impact | Runway with AI COGS growth scenarios. |
| Optimiser | Ranked savings opportunities. |

## 4. Wireframe (Primary Screen)

```text
AI COGS: $41.2k/mo (18% of revenue)  ▲ 12% MoM   Runway impact: -1.4 mo
Opportunities                               Savings/mo   Quality risk
① Enable prompt caching on chat             $11,300      none
② Route 'summaries' to small model          $ 6,100      -1% judge
③ CSV instead of JSON in report prompts     $ 2,050      none
④ Semantic cache FAQ bot (est. 28% hits)    $ 1,700      low
```

## 5. Visual Language

| Token | Value |
|---|---|
| Primary accent | `#D946EF` (fuchsia) |
| Neutral surface | `#0F1117` dark / `#FAFAF9` light |
| Success / Warning / Danger | `#22C55E` / `#F59E0B` / `#EF4444` |
| Type | Inter for UI, JetBrains Mono for code, tokens and numbers |
| Spacing scale | 4 / 8 / 12 / 16 / 24 / 32 px |
| Radius | 8px cards, 6px inputs, full for pills |

## 6. States

| State | Treatment |
|---|---|
| Untagged spend | Warning chip with % and link to SDK docs. |

## 7. Accessibility

- WCAG 2.2 AA contrast in both themes; never encode meaning with colour alone (pair with icon or label).
- Full keyboard navigation with visible focus rings; `/` focuses search, `?` opens shortcuts.
- Charts ship with a data-table fallback and `aria-describedby` summaries.
- Respect `prefers-reduced-motion`; streaming text is announced politely via `aria-live`.


---


# Document: BRAIN.md

# TokenLedger: Brain

> Second brain for this project: concepts, mental models, research, ideas and decisions. Keep it messy and alive.

## 1. Why This Project

It connects deep technical levers (tokens, caches, model choice) with the business metrics investors care about (burn, CAC, margins), which is the language of AI startups.

## 2. Concept Primers

### LLMs

Large Language Models: transformer networks trained on large text corpora to predict the next token, then aligned (SFT and RLHF/RLAIF) to follow instructions and use tools.

- **Prompting**: System prompts, few-shot examples, structured outputs, tool use.
- **Sampling**: Temperature, top-p and max tokens shape determinism and length.
- **Evals**: Task-specific test sets plus LLM-as-judge with calibrated rubrics.
- **Routing**: Sending each request to the cheapest model that meets its quality bar.

> **Mental model:** Treat the LLM as a probabilistic component. Wrap it with evals, guardrails, retries and observability, the same way you would a flaky network dependency.

### Tokenization

Converting raw text into the integer token IDs a model consumes. Subword algorithms (BPE, WordPiece, Unigram) balance vocabulary size against sequence length.

- **BPE**: Byte-Pair Encoding: iteratively merges the most frequent adjacent pair; byte-level BPE never hits unknown tokens.
- **Unigram LM**: Starts with a large vocabulary and prunes tokens that least reduce corpus likelihood (SentencePiece).
- **Fertility**: Average tokens per word; high fertility means higher cost and less effective context for that language.
- **Special tokens**: BOS/EOS/PAD and chat-template markers that structure model input.

> **Mental model:** Tokens are the unit of cost, latency and context. The same sentence can cost 3x more in Hindi than in English, and that 'token tax' is a product and fairness issue.

### Caches

Storing results of expensive operations for reuse. In LLM systems this means exact response caches, semantic caches, embedding caches, and provider-side prompt/KV caching.

- **Hit ratio**: Fraction of requests served from cache; the core ROI metric.
- **Semantic cache**: Returns a cached answer if a new query is similar enough (embedding distance < threshold).
- **Prompt caching**: Provider reuses computed KV for a repeated prompt prefix, cutting cost and latency.
- **Invalidation / TTL**: When cached answers become stale; famously one of the two hard problems.

> **Mental model:** A cache is a bet that the future looks like the past. A wrong semantic cache hit costs more than a miss, so tune thresholds for precision.

### Burn Rate

How fast a company spends cash. Gross burn is total monthly spend. Net burn is spend minus revenue. Runway = cash ÷ net burn.

- **Gross vs net burn**: Total outflow vs outflow minus inflow.
- **Runway**: Months until cash hits zero at the current (or projected) net burn.
- **Burn multiple**: Net burn ÷ net new ARR; efficiency of growth spending (< 1.5 is good).
- **Default alive**: Whether current trajectory reaches profitability before cash runs out.

> **Mental model:** Burn is a lagging indicator of decisions made months ago. Model the decisions (hires, contracts, pricing), not only the totals.

### CAC

Customer Acquisition Cost: total sales and marketing spend ÷ new customers acquired over a period. It is judged against LTV and payback period.

- **Blended vs paid CAC**: All customers vs only those attributed to paid channels.
- **LTV:CAC**: Lifetime value relative to acquisition cost; ~3:1 is a common healthy benchmark.
- **CAC payback**: Months of gross-margin-adjusted revenue needed to recover CAC.
- **Attribution**: Assigning credit to touchpoints (first/last touch, linear, data-driven, MMM).

> **Mental model:** Blended CAC hides channel truth. Always slice by channel, cohort and segment, and include fully loaded costs (salaries, tools).

## 3. What I Want to Learn

- [ ] AI unit economics.
- [ ] Cost attribution design.
- [ ] Simulation of optimisation policies.

## 4. Reading & Research List

- a16z, *The New Business of AI* (2020)
- Provider pricing & prompt caching docs
- SaaS gross margin benchmarks (KeyBanc, OpenView)

## 5. Experiments to Run

| # | Hypothesis | How to test |
|---|---|---|
| 1 | Top 5% users drive > 40% of AI COGS | Usage distribution analysis. |
| 2 | Format optimisation saves ≥ 10% tokens | Sample payload rewrite. |

## 6. Ideas Backlog

- Real-time spend alerts per customer.
- Auto-generated pricing recommendations.
- Investor-ready AI margin report.

## 7. Decision Log

| Date | Decision | Reason |
|---|---|---|
| YYYY-MM-DD | Metadata-only default | Customers won't send prompts to a finance tool. |

## 8. Scratchpad

- _Dump raw thoughts, links and half-formed ideas here._


---


# Document: CLAUDE.md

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


---
