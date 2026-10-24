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
