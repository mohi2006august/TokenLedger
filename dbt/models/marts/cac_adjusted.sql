-- cac_adjusted.sql
with customer_costs as (
    select
        customer_id,
        sum(cost_usd) as total_inference_cost
    from {{ ref('stg_usage_events') }}
    group by customer_id
),

cohort_data as (
    select
        b.cohort_month,
        count(case when b.monthly_revenue > 0 then 1 end) as new_paying_customers,
        sum(case when b.plan = 'free_trial' or b.status = 'trial' then coalesce(c.total_inference_cost, 0) else 0 end) as trial_inference_spend,
        sum(case when b.monthly_revenue > 0 then (b.monthly_revenue - coalesce(c.total_inference_cost, 0)) else 0 end) as total_cohort_margin
    from {{ ref('stg_customer_billing') }} b
    left join customer_costs c on b.customer_id = c.customer_id
    group by b.cohort_month
),

benchmarks as (
    -- Baseline Sales & Marketing allocation per cohort
    select
        cohort_month,
        case
            when cohort_month = '2024-07' then 24000.00
            when cohort_month = '2024-08' then 28000.00
            when cohort_month = '2024-09' then 32000.00
            else 35000.00
        end as sm_spend
    from cohort_data
)

select
    cd.cohort_month,
    bm.sm_spend,
    cd.trial_inference_spend,
    bm.sm_spend + cd.trial_inference_spend as fully_loaded_acquisition_cost,
    cd.new_paying_customers,
    round(bm.sm_spend / nullif(cd.new_paying_customers, 0), 2) as standard_cac,
    round((bm.sm_spend + cd.trial_inference_spend) / nullif(cd.new_paying_customers, 0), 2) as ai_adjusted_cac,
    round(((cd.trial_inference_spend) / nullif(bm.sm_spend, 0)) * 100, 1) as cac_inflation_pct,
    round(cd.total_cohort_margin / nullif(cd.new_paying_customers, 0), 2) as avg_monthly_margin_per_customer,
    round((bm.sm_spend / nullif(cd.new_paying_customers, 0)) / nullif(cd.total_cohort_margin / nullif(cd.new_paying_customers, 0), 0), 1) as standard_payback_months,
    round(((bm.sm_spend + cd.trial_inference_spend) / nullif(cd.new_paying_customers, 0)) / nullif(cd.total_cohort_margin / nullif(cd.new_paying_customers, 0), 0), 1) as ai_adjusted_payback_months
from cohort_data cd
join benchmarks bm on cd.cohort_month = bm.cohort_month
order by cd.cohort_month asc
