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
