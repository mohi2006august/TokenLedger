use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageEvent {
    #[serde(default = "generate_id")]
    pub id: String,
    pub ts: DateTime<Utc>,
    pub provider: String,
    pub model: String,
    pub customer_id: String,
    pub feature: String,
    pub plan: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_read_tokens: u64,
    #[serde(default)]
    pub cache_write_tokens: u64,
    pub latency_ms: u32,
    #[serde(default)]
    pub cost_usd: Option<Decimal>,
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
}

fn generate_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestBatchRequest {
    pub events: Vec<UsageEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestBatchResponse {
    pub accepted: usize,
    pub total_cost_usd: Decimal,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerBilling {
    pub customer_id: String,
    pub customer_name: String,
    pub plan: String,
    pub monthly_revenue: Decimal,
    pub status: String,       // "active", "trial", "churned"
    pub cohort_month: String, // "YYYY-MM"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerMargin {
    pub customer_id: String,
    pub customer_name: String,
    pub plan: String,
    pub monthly_revenue: Decimal,
    pub inference_cost: Decimal,
    pub gross_margin: Decimal,
    pub gross_margin_pct: Decimal,
    pub total_requests: u64,
    pub total_tokens: u64,
    pub top_features: Vec<CustomerFeatureBreakdown>,
    pub is_negative_margin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerFeatureBreakdown {
    pub feature: String,
    pub cost_usd: Decimal,
    pub requests: u64,
    pub tokens: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureCostSummary {
    pub feature: String,
    pub total_cost: Decimal,
    pub total_tokens: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub request_count: u64,
    pub avg_latency_ms: f64,
    pub cost_per_request: Decimal,
    pub cost_share_pct: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BurnRunwaySummary {
    pub monthly_revenue: Decimal,
    pub ai_cogs: Decimal,
    pub other_cogs: Decimal,
    pub total_cogs: Decimal,
    pub gross_profit: Decimal,
    pub gross_margin_pct: Decimal,
    pub operating_expenses: Decimal,
    pub gross_burn: Decimal,
    pub net_burn: Decimal,
    pub cash_balance: Decimal,
    pub runway_months: Decimal,
    pub ai_cogs_share_of_burn_pct: Decimal,
    pub growth_scenarios: Vec<RunwayScenario>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunwayScenario {
    pub scenario: String,
    pub monthly_growth_rate_pct: Decimal,
    pub ai_cogs_month_3: Decimal,
    pub ai_cogs_month_6: Decimal,
    pub projected_net_burn_6m: Decimal,
    pub runway_months: Decimal,
    pub runway_delta_months: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacCohort {
    pub cohort_month: String,
    pub sales_marketing_spend: Decimal,
    pub trial_inference_spend: Decimal,
    pub fully_loaded_cac: Decimal,
    pub new_paying_customers: u64,
    pub cac_per_customer_standard: Decimal,
    pub cac_per_customer_ai_adjusted: Decimal,
    pub avg_monthly_margin_per_customer: Decimal,
    pub standard_payback_months: Decimal,
    pub ai_adjusted_payback_months: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacPaybackSummary {
    pub total_sm_spend: Decimal,
    pub total_trial_inference_spend: Decimal,
    pub total_paying_customers: u64,
    pub blended_standard_cac: Decimal,
    pub blended_ai_adjusted_cac: Decimal,
    pub cac_inflation_pct: Decimal,
    pub blended_standard_payback_months: Decimal,
    pub blended_ai_adjusted_payback_months: Decimal,
    pub cohorts: Vec<CacCohort>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavingsOpportunity {
    pub id: String,
    pub title: String,
    pub description: String,
    pub lever_type: String, // "prompt_caching", "model_routing", "format_compression", "semantic_cache"
    pub target_feature: String,
    pub estimated_savings_monthly: Decimal,
    pub estimated_savings_pct: Decimal,
    pub quality_risk: String, // "none", "low", "-1% judge", "medium"
    pub implementation_effort: String, // "easy (SDK flag)", "moderate", "code change"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizerSimulateRequest {
    pub target_feature: Option<String>,
    pub enable_caching: Option<bool>,
    pub cache_hit_rate_target_pct: Option<Decimal>,
    pub target_model_downgrade: Option<String>,
    pub enable_format_compression: Option<bool>,
    pub enable_semantic_cache: Option<bool>,
    pub semantic_similarity_threshold: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizerSimulateResponse {
    pub current_monthly_ai_cogs: Decimal,
    pub projected_monthly_ai_cogs: Decimal,
    pub total_monthly_savings: Decimal,
    pub savings_percentage: Decimal,
    pub runway_extension_months: Decimal,
    pub opportunities: Vec<SavingsOpportunity>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingPlanSimulationInput {
    pub plan_name: String,
    pub current_price: Decimal,
    pub proposed_price: Decimal,
    pub token_allowance: u64,
    pub overage_rate_per_million: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingSimulateRequest {
    pub plans: Vec<PricingPlanSimulationInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanSimulationResult {
    pub plan_name: String,
    pub customer_count: usize,
    pub current_mrr: Decimal,
    pub projected_base_mrr: Decimal,
    pub projected_overage_revenue: Decimal,
    pub projected_total_mrr: Decimal,
    pub inference_cost: Decimal,
    pub current_gross_margin_pct: Decimal,
    pub projected_gross_margin_pct: Decimal,
    pub customers_with_overage: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingSimulateResponse {
    pub total_current_revenue: Decimal,
    pub total_projected_revenue: Decimal,
    pub total_inference_cost: Decimal,
    pub current_blended_margin_pct: Decimal,
    pub projected_blended_margin_pct: Decimal,
    pub net_mrr_impact: Decimal,
    pub plan_results: Vec<PlanSimulationResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutiveSummary {
    pub monthly_revenue: Decimal,
    pub monthly_ai_cogs: Decimal,
    pub ai_cogs_pct_of_revenue: Decimal,
    pub gross_margin_pct: Decimal,
    pub mom_ai_cogs_growth_pct: Decimal,
    pub runway_months: Decimal,
    pub runway_impact_from_ai_cogs: Decimal,
    pub total_requests: u64,
    pub total_tokens: u64,
    pub untagged_spend_usd: Decimal,
    pub untagged_spend_pct: Decimal,
    pub negative_margin_customers_count: usize,
    pub total_customers_count: usize,
    pub top_savings_opportunity_usd: Decimal,
    pub top_savings_opportunity_title: String,
}
