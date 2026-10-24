use crate::models::*;
use crate::optimizer::OptimizerEngine;
use crate::pricing::PricingCatalog;
use crate::store::StorageEngine;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use std::sync::Arc;

pub struct AppState {
    pub store: Arc<StorageEngine>,
    pub catalog: Arc<PricingCatalog>,
    pub optimizer: Arc<OptimizerEngine>,
}

#[derive(Debug, Deserialize)]
pub struct QueryEventsParams {
    pub limit: Option<usize>,
    pub customer_id: Option<String>,
    pub feature: Option<String>,
}

// Health check
pub async fn health_handler() -> &'static str {
    "ok"
}

// Summary KPI endpoint for top banner / dashboard
pub async fn summary_handler(State(state): State<Arc<AppState>>) -> Json<ExecutiveSummary> {
    let summary = state.store.get_executive_summary();
    Json(summary)
}

// POST /v1/events - Batch Ingestion
pub async fn ingest_events_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<IngestBatchRequest>,
) -> (StatusCode, Json<IngestBatchResponse>) {
    let resp = state.store.ingest_batch(payload.events);
    (StatusCode::CREATED, Json(resp))
}

// GET /v1/events - Query Recent Events
pub async fn get_events_handler(
    State(state): State<Arc<AppState>>,
    Query(params): Query<QueryEventsParams>,
) -> Json<Vec<UsageEvent>> {
    let limit = params.limit.unwrap_or(50).min(500);
    let events = state.store.get_recent_events(
        limit,
        params.customer_id.as_deref(),
        params.feature.as_deref(),
    );
    Json(events)
}

// GET /v1/margins - Unit Economics / Customer Margins
pub async fn margins_handler(State(state): State<Arc<AppState>>) -> Json<Vec<CustomerMargin>> {
    let margins = state.store.get_margins();
    Json(margins)
}

// GET /v1/features - Cost per Feature
pub async fn features_handler(State(state): State<Arc<AppState>>) -> Json<Vec<FeatureCostSummary>> {
    let features = state.store.get_features();
    Json(features)
}

// GET /v1/burn - Burn Rate & AI COGS Runway Scenarios
pub async fn burn_handler(State(state): State<Arc<AppState>>) -> Json<BurnRunwaySummary> {
    let burn = state.store.get_burn_summary();
    Json(burn)
}

// GET /v1/cac - AI-Adjusted CAC & Payback Cohorts
pub async fn cac_handler(State(state): State<Arc<AppState>>) -> Json<CacPaybackSummary> {
    let cac = state.store.get_cac_summary();
    Json(cac)
}

// POST /v1/optimizer/simulate - Caching & Routing Savings Simulations
pub async fn optimizer_simulate_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<OptimizerSimulateRequest>,
) -> Json<OptimizerSimulateResponse> {
    let result = state.optimizer.simulate(&payload);
    Json(result)
}

// POST /v1/pricing/simulate - Plan limits and overage pricing simulator
pub async fn pricing_simulate_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<PricingSimulateRequest>,
) -> Json<PricingSimulateResponse> {
    let result = state.optimizer.simulate_pricing(&payload);
    Json(result)
}

// GET /v1/pricing - Pricing Catalog
pub async fn pricing_catalog_handler(
    State(state): State<Arc<AppState>>,
) -> Json<serde_json::Value> {
    let map = state.catalog.get_catalog_map();
    Json(serde_json::to_value(map).unwrap_or_default())
}

// POST /v1/seed - Seed Demo Data
pub async fn seed_handler(State(state): State<Arc<AppState>>) -> &'static str {
    crate::seed::seed_demo_data(&state.store);
    "demo data seeded successfully"
}
