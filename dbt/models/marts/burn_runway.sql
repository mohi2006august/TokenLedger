-- burn_runway.sql
with current_revenue as (
    select sum(monthly_revenue) as total_revenue
    from {{ ref('stg_customer_billing') }}
),

current_ai_cogs as (
    select sum(cost_usd) as total_ai_cogs
    from {{ ref('stg_usage_events') }}
),

financial_params as (
    select
        2100000.00 as cash_balance,
        12500.00 as other_cogs,
        145000.00 as opex
)

select
    r.total_revenue,
    c.total_ai_cogs,
    f.other_cogs,
    (c.total_ai_cogs + f.other_cogs) as total_cogs,
    (r.total_revenue - (c.total_ai_cogs + f.other_cogs)) as gross_profit,
    round(((r.total_revenue - (c.total_ai_cogs + f.other_cogs)) / r.total_revenue) * 100, 2) as gross_margin_pct,
    f.opex as operating_expenses,
    (c.total_ai_cogs + f.other_cogs + f.opex) as gross_burn,
    ((c.total_ai_cogs + f.other_cogs + f.opex) - r.total_revenue) as net_burn,
    f.cash_balance,
    round(f.cash_balance / ((c.total_ai_cogs + f.other_cogs + f.opex) - r.total_revenue), 1) as runway_months,
    round((c.total_ai_cogs / (c.total_ai_cogs + f.other_cogs + f.opex)) * 100, 1) as ai_cogs_share_of_burn_pct
from current_revenue r
cross join current_ai_cogs c
cross join financial_params f
