use tracing_subscriber::EnvFilter;
use vecinfra_common::ServerConfig;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let config = match ServerConfig::load() {
        Ok(cfg) => cfg,
        Err(e) => {
            tracing::error!("Failed to load server configuration: {e}");
            std::process::exit(1);
        }
    };

    let app = vecinfra_server::build_default_app();

    let bind_addr = config.bind_addr();
    tracing::info!("VecInfra server listening on {bind_addr}");
    let listener = tokio::net::TcpListener::bind(&bind_addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
