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
