# @tokenledger/sdk

TypeScript & Node.js SDK for TokenLedger FinOps.

## Usage

```typescript
import { withTag, wrapOpenAI, flush } from "@tokenledger/sdk";
import OpenAI from "openai";

const openai = wrapOpenAI(new OpenAI());

await withTag({ customerId: "cust_acme_corp", feature: "chat", plan: "pro" }, async () => {
  const completion = await openai.chat.completions.create({
    model: "gpt-4o",
    messages: [{ role: "user", content: "Summarize recent activity." }],
  });
});

await flush();
```
