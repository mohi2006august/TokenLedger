# TokenLedger Python SDK

FinOps for AI startups that attributes LLM token spend per customer and feature, connecting tokens to gross margin, burn rate, and CAC payback.

## Quickstart

```python
import tokenledger
from tokenledger.integrations.openai import instrument_openai_client
from openai import OpenAI

# 1. Initialize client
client = instrument_openai_client(OpenAI())

# 2. Tag context
with tokenledger.tag(customer_id="cust_acme_corp", feature="chat", plan="enterprise"):
    response = client.chat.completions.create(
        model="gpt-4o",
        messages=[{"role": "user", "content": "Analyze our Q3 churn rate"}],
    )

# 3. Flushed automatically in background; or flush manually on process exit
tokenledger.flush()
```

## Features

- **Context Tagging**: `with tokenledger.tag(...)` sets ambient context via `contextvars`.
- **Sub-millisecond Overhead**: Ingestion queued asynchronously via background daemon thread.
- **Provider KV-Cache Tracking**: Accurately records cached prompt read and write tokens.
- **Zero App Crashes**: Fails silently with internal counters if buffer is full; never disrupts production inference.
