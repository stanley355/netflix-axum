use crate::envs::Envs;

mod api_caches;
mod api_query;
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
        "production" => base_cors.allow_origin(trusted_domains.parse::<HeaderValue>()?),
        _ => base_cors.allow_origin("http://localhost:3000".parse::<HeaderValue>()?),
    };

    let tracing_filter = tracing_subscriber::EnvFilter::new(
        "info,tower_http::trace::make_span=debug,tower_http::trace::on_response=debug,tower_http::trace::on_request=debug",
    );

    tracing_subscriber::fmt()
        .with_env_filter(tracing_filter)
        .init();

    let pool = db::build_pool().await?;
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
