-- customer_margin.sql
with monthly_usage as (
    select
        customer_id,
        count(*) as total_requests,
        sum(input_tokens + output_tokens + cache_read_tokens + cache_write_tokens) as total_tokens,
        sum(cost_usd) as inference_cost
    from {{ ref('stg_usage_events') }}
    group by customer_id
),

joined as (
    select
        coalesce(b.customer_id, u.customer_id) as customer_id,
        coalesce(b.customer_name, u.customer_id) as customer_name,
        coalesce(b.plan, 'custom') as plan,
        coalesce(b.monthly_revenue, 0) as monthly_revenue,
        coalesce(u.inference_cost, 0) as inference_cost,
        coalesce(b.monthly_revenue, 0) - coalesce(u.inference_cost, 0) as gross_margin,
        case
            when coalesce(b.monthly_revenue, 0) > 0 then
                round(((coalesce(b.monthly_revenue, 0) - coalesce(u.inference_cost, 0)) / b.monthly_revenue) * 100, 2)
            when coalesce(u.inference_cost, 0) > 0 then -100.00
            else 0.00
        end as gross_margin_pct,
        coalesce(u.total_requests, 0) as total_requests,
        coalesce(u.total_tokens, 0) as total_tokens,
        case when (coalesce(b.monthly_revenue, 0) - coalesce(u.inference_cost, 0)) < 0 then true else false end as is_negative_margin
    from {{ ref('stg_customer_billing') }} b
    full outer join monthly_usage u on b.customer_id = u.customer_id
)

select * from joined
order by inference_cost desc
