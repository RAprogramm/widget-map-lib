//! Widget Map Tile Server.
//!
//! Proxy server for caching and serving map tiles from upstream providers.
//! Designed to improve tile loading performance in regions with limited
//! connectivity to standard tile servers.

mod cache;
mod config;
mod error;
mod proxy;
mod routes;

use std::sync::Arc;

use axum::Router;
use tower_http::compression::CompressionLayer;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::cache::TileCache;
use crate::config::Config;

/// Application state shared across handlers.
#[derive(Clone)]
pub struct AppState {
    /// Tile cache.
    pub cache: TileCache,
    /// HTTP client for upstream requests.
    pub client: reqwest::Client,
    /// Configuration.
    pub config: Arc<Config>,
}

/// Entry point for the tile server.
#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "widget_map_server=info,tower_http=info".into()),
        )
        .init();

    let config = Config::from_env();
    let addr = config.listen_addr();

    tracing::info!("Starting Widget Map Tile Server on {}", addr);
    tracing::info!("Cache size: {} tiles", config.cache_size);
    tracing::info!("Upstream URL: {}", config.upstream_url);

    let state = AppState {
        cache: TileCache::new(config.cache_size),
        client: reqwest::Client::builder()
            .user_agent("widget-map-server/0.1.0")
            .build()
            .expect("Failed to create HTTP client"),
        config: Arc::new(config),
    };

    let app = Router::new()
        .merge(routes::tile_routes())
        .merge(routes::health_routes())
        .layer(CompressionLayer::new())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind address");

    tracing::info!("Listening on {}", addr);

    axum::serve(listener, app)
        .await
        .expect("Server error");
}
