# TokenLedger

> **FinOps for AI startups** that tracks LLM token spend per feature and per customer and connects it to gross margin, burn rate and CAC payback.

[![Backend](https://img.shields.io/badge/Backend-Rust%20(Axum%20%2B%20Tokio)-orange.svg)](backend/)
[![Frontend](https://img.shields.io/badge/Frontend-Next.js%2015%20(React%2019%20%2B%20Tailwind)-black.svg)](web/)
[![Python SDK](https://img.shields.io/badge/SDK-Python-blue.svg)](sdk-python/)
[![TS SDK](https://img.shields.io/badge/SDK-TypeScript-blue.svg)](sdk-ts/)
[![dbt](https://img.shields.io/badge/Pipelines-dbt-FF694B.svg)](dbt/)

TokenLedger instruments LLM calls (via lightweight Python & TypeScript SDKs or gateways) to attribute tokens and inference costs to customer, feature and plan. It joins this with billing (Stripe) and finance data to compute:
- **Per-customer gross margins** (identifying unprofitable customer accounts in real-time).
- **AI COGS in monthly burn rate** and cash runway projections under MoM growth scenarios.
- **AI-adjusted CAC & payback periods**, attributing free-trial and freemium inference costs directly to acquisition cohorts.
- **Automated savings playbook**, simulating ROI from provider prompt KV-caching, model routing/downgrades, format compression (JSON→CSV), and semantic caching.

---

## Architecture Overview

```mermaid
flowchart LR
  APP[App + SDK<br/>Python · TypeScript] -->|Async Ingest| ING[Rust Axum Backend<br/>Port 8000]
  GW[LLM Gateway] --> ING
  PRICE[Pricing Catalog<br/>pricing/catalog.yaml] --> ING
  STRIPE[Stripe Billing] --> ING
  FIN[Finance & Burn] --> ING
  ING --> STORE[(SQLite / ClickHouse)]
  STORE --> OPT[Savings Optimizer Engine<br/>Cache · Routing · Compression]
  STORE --> DASH[Next.js Dashboard<br/>Port 3000]
  OPT --> DASH
```

---

## Repository Layout

```text
TokenLedger/
├── backend/          # High-performance Rust backend (Axum, Tokio, Rusqlite, Serde)
│   ├── src/
│   │   ├── main.rs       # Server bootstrap, CORS, tracing & startup seeding
│   │   ├── models.rs     # Core FinOps domain types & request/response payloads
│   │   ├── pricing.rs    # Versioned price resolution & Decimal token calculation
│   │   ├── store.rs      # High-speed storage engine & unit-economics aggregations
│   │   ├── optimizer.rs  # Policy simulation engine (caching, routing, format)
│   │   ├── routes.rs     # Axum API route handlers (/v1/*)
│   │   └── seed.rs       # Realistic seed dataset for AI startups
│   └── Cargo.toml
├── sdk-python/       # Python SDK with context tagging & OpenAI/Anthropic hooks
│   ├── tokenledger/
│   │   ├── client.py     # Sub-millisecond async daemon queue & batch poster
│   │   ├── context.py    # with tokenledger.tag(...) context manager
│   │   └── integrations/ # Auto-instrumentation for OpenAI & Anthropic clients
│   └── tests/
├── sdk-ts/           # TypeScript & Node.js SDK
│   ├── src/
│   │   ├── client.ts     # Async batcher and client
│   │   ├── context.ts    # AsyncLocalStorage ambient tag management
│   │   └── integrations/ # wrapOpenAI interceptor
│   └── tsconfig.json
├── pricing/          # Provider & model pricing catalog
│   ├── catalog.yaml      # Versioned rates for OpenAI, Anthropic, Google, DeepSeek
│   ├── catalog.py        # Python pricing engine & precision Decimal math
│   └── tests/
├── dbt/              # Analytical marts for FinOps analytics
│   ├── dbt_project.yml
│   └── models/
│       ├── staging/      # stg_usage_events, stg_customer_billing
│       └── marts/        # customer_margin, feature_cost, cac_adjusted, burn_runway
├── web/              # Modern Next.js 15 + Tailwind CSS dashboard
│   ├── app/              # App router (Executive Wireframe, Margins, Burn, CAC, Simulator)
│   └── package.json
├── docker-compose.yml
├── Dockerfile.backend
└── README.md
```

---

## Quickstart

### 1. Run the Rust Backend

Prerequisites: Rust 1.80+ installed.

```bash
cd backend
cargo run
```
The backend initializes the local database, seeds realistic AI startup data, and starts listening on `http://localhost:8000`.

### 2. Run the Next.js Web Dashboard

Prerequisites: Node.js 18+ and npm/pnpm.

```bash
cd web
npm run dev
```
Open [http://localhost:3000](http://localhost:3000) to view the live FinOps executive dashboard.

### 3. Run with Docker Compose

```bash
docker compose up
```

---

## Using the SDKs

### Python SDK

```python
import tokenledger
from tokenledger.integrations.openai import instrument_openai_client
from openai import OpenAI

# 1. Initialize client
client = instrument_openai_client(OpenAI())

# 2. Tag context (ambient ContextVars)
with tokenledger.tag(customer_id="cust_acme_corp", feature="chat", plan="enterprise"):
    response = client.chat.completions.create(
        model="gpt-4o",
        messages=[{"role": "user", "content": "Analyze our Q3 churn rate"}],
    )

# 3. Flush on exit
tokenledger.flush()
```

### TypeScript SDK

```typescript
import { withTag, wrapOpenAI, flush } from "@tokenledger/sdk";
import OpenAI from "openai";

const openai = wrapOpenAI(new OpenAI());

await withTag({ customerId: "cust_acme_corp", feature: "chat", plan: "pro" }, async () => {
  const completion = await openai.chat.completions.create({
    model="gpt-4o",
    messages: [{ role: "user", content: "Summarize recent activity." }],
  });
});

await flush();
```

---

## API Reference

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/v1/summary` | Real-time executive FinOps KPIs (AI COGS, Margin %, Runway impact, Untagged spend) |
| `POST` | `/v1/events` | High-throughput batch ingestion of token usage events |
| `GET` | `/v1/events` | Query recent events filtered by customer, feature, or plan |
| `GET` | `/v1/margins` | Per-customer revenue vs inference cost, gross margin $, and margin % |
| `GET` | `/v1/features` | Spend, request count, tokens, and average latency by application feature |
| `GET` | `/v1/burn` | Monthly gross/net burn, runway months, and 3 AI COGS growth scenarios |
| `GET` | `/v1/cac` | Standard vs AI-Adjusted CAC incorporating free trial inference costs |
| `POST` | `/v1/optimizer/simulate` | Replay policies to project savings from KV-caching, routing, and compression |
| `POST` | `/v1/pricing/simulate` | Test plan token limits and overage pricing models against usage distributions |
| `GET` | `/v1/pricing` | Current versioned pricing catalog schedule |
| `POST` | `/v1/seed` | Seed or reset realistic startup test dataset |

---

## Documentation

All specifications, architectural blueprints, product requirements, and visual guidelines are consolidated into the documentation package:

📄 **[TokenLedger_Documentation.docx](TokenLedger_Documentation.docx)**

### Consolidated Sections Included:
- **Product Requirements (PRD)**: Problem statement, user personas, success metrics, and functional requirements (`FR-01` to `FR-07`).
- **System Architecture**: High-level data flows, ClickHouse/SQLite topology, failure modes, and observability.
- **Technical Specification**: Technology stack, high-precision `Decimal` financial models, and savings simulation algorithms.
- **Design Document**: Design principles, UI wireframes, visual design tokens (`#D946EF` accent, dark `#0F1117`), and WCAG 2.2 accessibility.
- **Concept Primers & Brain**: Deep-dives into LLM token economics, subword fertility, KV-prompt caching discounts, burn rate calculations, and AI-adjusted CAC payback.
- **Assistant Guidance**: Architectural invariants and coding conventions.

---

## License

MIT
