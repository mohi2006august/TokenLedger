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
