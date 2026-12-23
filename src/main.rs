use axum::{Router, routing::get};
mod db;
mod envs;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let pool = db::build_db_pool().await?;
    // build our application with a route
    let host_address = envs::Envs::HostAddress.get()?;

    let listener = tokio::net::TcpListener::bind(&host_address).await?;
    let app = Router::new().route("/", get(|| async { "Hello, World!" }));
    println!("Server started at {}", &host_address);
    axum::serve(listener, app).await?;
    Ok(())
}

// basic handler that responds with a static string
async fn root() -> &'static str {
    "Hello, World!"
}
