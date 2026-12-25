use tracing::info;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt as _, util::SubscriberInitExt as _};

mod config;
mod di;

#[tokio::main]
async fn main() {
    let cfg = config::parse_from_fs().unwrap_or_else(|err| panic!("Failed to load config: {err}"));
    info!(log_filter = %cfg.logging.dirs, "Loaded config");

    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::builder().parse_lossy(cfg.logging.dirs.as_ref()))
        .init();

    let container = di::init(cfg)
        .await
        .expect("initialize application dependencies");

    container.close().await;
    info!("Container closed");
}
