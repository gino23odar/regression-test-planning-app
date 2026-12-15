use testpilot::{
    config::Config,
    error::BoxError,
    persistence::{database, demo},
    web,
};

#[tokio::main]
async fn main() -> Result<(), BoxError> {
    tracing_subscriber::fmt::init();
    let config = Config::from_env()?;
    let access = web::auth::AccessConfig::from_env()?;
    let db_path = config.db_path.clone();

    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => {}
        [flag] if flag == "--seed-demo" => {
            let seeded = tokio::task::spawn_blocking(move || demo::seed_path(&db_path)).await??;
            if seeded {
                println!("Demo workspace created.");
            } else {
                println!("Workspace is not empty; no data changed.");
            }
            return Ok(());
        }
        _ => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Usage: testpilot [--seed-demo]",
            )
            .into());
        }
    }

    // rusqlite uses blocking I/O; do not block the async executor
    tokio::task::spawn_blocking(move || database::initialize(&db_path)).await??;

    let listener = tokio::net::TcpListener::bind(config.addr).await?;
    tracing::info!(address = %listener.local_addr()?, "TestPilot started");
    axum::serve(listener, web::router_with_access(config.db_path, access))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        match signal(SignalKind::terminate()) {
            Ok(mut terminate) => {
                tokio::select! {
                    result = tokio::signal::ctrl_c() => {
                        if let Err(error) = result {
                            tracing::error!(
                                %error,
                                "Could not listen for shutdown signal"
                            );
                        }
                    }
                    _ = terminate.recv() => {}
                }

                return;
            }
            Err(error) => {
                tracing::error!(
                    %error,
                    "Could not listen for SIGTERM"
                );
            }
        }
    }

    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::error!(
            %error,
            "Could not listen for shutdown signal"
        );
    }
}
