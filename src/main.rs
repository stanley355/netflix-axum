use axum::Router;
mod api_caches;
mod api_query;
mod db;
mod envs;
mod middlewares;
mod schema;
mod tmdb;
mod utils;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let pool = db::build_pool().await?;
    let host_address = envs::Envs::HostAddress.get()?;

    let listener = tokio::net::TcpListener::bind(&host_address).await?;
    let app = Router::new().nest("/tmdb", tmdb::routes()).with_state(pool);

    println!("Server started at {}", &host_address);
    axum::serve(listener, app).await?;
    Ok(())
}
