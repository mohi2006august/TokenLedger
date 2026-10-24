-- feature_cost.sql
with aggregated as (
    select
        feature,
        count(*) as request_count,
        sum(input_tokens) as input_tokens,
        sum(output_tokens) as output_tokens,
        sum(cache_read_tokens) as cache_read_tokens,
        sum(cache_write_tokens) as cache_write_tokens,
        sum(input_tokens + output_tokens + cache_read_tokens + cache_write_tokens) as total_tokens,
        sum(cost_usd) as total_cost,
        avg(latency_ms) as avg_latency_ms
    from {{ ref('stg_usage_events') }}
    group by feature
),

totals as (
    select sum(total_cost) as grand_total_cost from aggregated
)

select
    a.feature,
    round(a.total_cost, 2) as total_cost,
    a.total_tokens,
    a.input_tokens,
    a.output_tokens,
    a.cache_read_tokens,
    a.cache_write_tokens,
    a.request_count,
    round(a.avg_latency_ms, 1) as avg_latency_ms,
    case when a.request_count > 0 then round(a.total_cost / a.request_count, 4) else 0 end as cost_per_request,
    case when t.grand_total_cost > 0 then round((a.total_cost / t.grand_total_cost) * 100, 2) else 0 end as cost_share_pct
from aggregated a
cross join totals t
order by a.total_cost desc
