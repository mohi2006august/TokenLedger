-- stg_usage_events.sql
select
    id as event_id,
    cast(ts as timestamp) as event_time,
    lower(trim(provider)) as provider,
    lower(trim(model)) as model,
    coalesce(nullif(trim(customer_id), ''), 'untagged') as customer_id,
    coalesce(nullif(trim(feature), ''), 'untagged') as feature,
    coalesce(nullif(trim(plan), ''), 'untracked') as plan,
    cast(input_tokens as bigint) as input_tokens,
    cast(output_tokens as bigint) as output_tokens,
    cast(coalesce(cache_read_tokens, 0) as bigint) as cache_read_tokens,
    cast(coalesce(cache_write_tokens, 0) as bigint) as cache_write_tokens,
    cast(latency_ms as integer) as latency_ms,
    cast(cost_usd as decimal(18, 6)) as cost_usd
from {{ source('raw_events', 'usage_events') }}
