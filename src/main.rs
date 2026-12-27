use crate::envs::Envs;

mod api_caches;
mod api_query;
mod cron;
mod db;
mod envs;
mod middlewares;
mod schema;
mod tmdb;
mod utils;

use axum::{
    Router,
    http::{HeaderValue, Method},
};
use sentry;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let app_env = Envs::AppEnv.get()?;

    let trusted_domains = Envs::TrustedDomains.get()?;
    let base_cors = CorsLayer::new()
        .allow_methods([Method::GET])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
        ])
        .allow_credentials(true);
    let cors = match app_env.as_str() {
        "production" => {
            let sentry_dsn = Envs::SentryDsn.get()?;
            let client_options = sentry::ClientOptions::new()
                .dsn(&sentry_dsn)
                .maybe_release(sentry::release_name!())
                // Enable tracing and capture all traces and spans.
                // Reduce this sample rate in production, or remove it to disable tracing.
                .traces_sample_rate(1.0)
                // Capture user IPs and potentially sensitive headers when using HTTP server integrations.
                // Review the data your app sends before enabling this option in production.
                .send_default_pii(true);
            let _guard = sentry::init(client_options);
            base_cors.allow_origin(trusted_domains.parse::<HeaderValue>()?)
        }
        _ => base_cors.allow_origin("http://localhost:3000".parse::<HeaderValue>()?),
    };

    let tracing_filter = tracing_subscriber::EnvFilter::new(
        "info,tower_http::trace::make_span=debug,tower_http::trace::on_response=debug,tower_http::trace::on_request=debug",
    );

    tracing_subscriber::fmt()
        .with_env_filter(tracing_filter)
        .init();

    let pool = db::build_pool().await?;
    let _scheduler = cron::start_cache_cleanup_job(pool.clone()).await?;
    let app = Router::new()
        .nest("/tmdb", tmdb::routes())
        .with_state(pool)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let host_address = envs::Envs::HostAddress.get()?;
    let listener = tokio::net::TcpListener::bind(&host_address).await?;
    println!("Server started at {}", &host_address);
    axum::serve(listener, app).await?;
    Ok(())
}
