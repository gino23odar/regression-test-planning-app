use testpilot::{config::Config, error::BoxError, persistence::database, web};

#[tokio::main]
async fn main() -> Result<(), BoxError> {
    tracing_subscriber::fmt::init();
    let config = Config::from_env()?;
    let db_path = config.db_path.clone();

    // rusqlite uses blocking I/O; do not block the async executor.
    tokio::task::spawn_blocking(move || database::initialize(&db_path)).await??;

    let listener = tokio::net::TcpListener::bind(config.addr).await?;
    tracing::info!(address = %listener.local_addr()?, "TestPilot started");
    axum::serve(listener, web::router(config.db_path))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::error!(%error, "Could not listen for shutdown signal");
    }
}
