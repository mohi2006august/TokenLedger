-- stg_customer_billing.sql
select
    trim(customer_id) as customer_id,
    trim(customer_name) as customer_name,
    trim(plan) as plan,
    cast(monthly_revenue as decimal(18, 2)) as monthly_revenue,
    lower(trim(status)) as status,
    trim(cohort_month) as cohort_month
from {{ source('billing', 'customer_billing') }}
