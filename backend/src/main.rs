mod models;
mod optimizer;
mod pricing;
mod routes;
mod seed;
mod store;

use axum::{
    routing::{get, post},
    Router,
};
use routes::AppState;
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "tokenledger_backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting TokenLedger FinOps Backend (Rust)...");

    // Initialize pricing catalog
    let catalog = Arc::new(pricing::PricingCatalog::new());

    // Storage engine
    let db_path =
        std::env::var("DATABASE_PATH").unwrap_or_else(|_| "local_data/tokenledger.db".to_string());
    let store = Arc::new(store::StorageEngine::new(catalog.clone(), &db_path));

    // Seed demo data if database is empty
    if store.get_margins().is_empty() {
        info!("No customer records found; seeding realistic startup FinOps data...");
        seed::seed_demo_data(&store);
        info!("Seed data loaded successfully!");
    }

    let optimizer = Arc::new(optimizer::OptimizerEngine::new(store.clone()));

    let app_state = Arc::new(AppState {
        store,
        catalog,
        optimizer,
    });

    // CORS configuration for web dashboard
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // API Routes
    let app = Router::new()
        .route("/health", get(routes::health_handler))
        .route("/v1/health", get(routes::health_handler))
        .route("/v1/summary", get(routes::summary_handler))
        .route(
            "/v1/events",
            post(routes::ingest_events_handler).get(routes::get_events_handler),
        )
        .route("/v1/margins", get(routes::margins_handler))
        .route("/v1/features", get(routes::features_handler))
        .route("/v1/burn", get(routes::burn_handler))
        .route("/v1/cac", get(routes::cac_handler))
        .route(
            "/v1/optimizer/simulate",
            post(routes::optimizer_simulate_handler),
        )
        .route(
            "/v1/pricing/simulate",
            post(routes::pricing_simulate_handler),
        )
        .route("/v1/pricing", get(routes::pricing_catalog_handler))
        .route("/v1/seed", post(routes::seed_handler))
        .layer(cors)
        .with_state(app_state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8000);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!("TokenLedger API server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
