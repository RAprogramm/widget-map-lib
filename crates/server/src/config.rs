//! Server configuration.
//!
//! Configuration loaded from environment variables.

use std::env;
use std::net::SocketAddr;

/// Default cache size (number of tiles).
const DEFAULT_CACHE_SIZE: usize = 10000;

/// Default server port.
const DEFAULT_PORT: u16 = 8080;

/// Default upstream tile URL template.
const DEFAULT_UPSTREAM: &str = "https://tile.openstreetmap.org/{z}/{x}/{y}.png";

/// Server configuration.
#[derive(Debug, Clone)]
pub struct Config {
    /// Server host.
    pub host: String,
    /// Server port.
    pub port: u16,
    /// Maximum number of tiles to cache.
    pub cache_size: usize,
    /// Upstream tile URL template.
    pub upstream_url: String,
    /// Cache TTL in seconds.
    pub cache_ttl_secs: u64,
}

impl Config {
    /// Loads configuration from environment variables.
    ///
    /// Environment variables:
    /// - `HOST`: Server host (default: "0.0.0.0")
    /// - `PORT`: Server port (default: 8080)
    /// - `CACHE_SIZE`: Maximum cached tiles (default: 10000)
    /// - `UPSTREAM_URL`: Upstream tile URL template
    /// - `CACHE_TTL`: Cache TTL in seconds (default: 86400)
    #[must_use]
    pub fn from_env() -> Self {
        Self {
            host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_owned()),
            port: env::var("PORT")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(DEFAULT_PORT),
            cache_size: env::var("CACHE_SIZE")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(DEFAULT_CACHE_SIZE),
            upstream_url: env::var("UPSTREAM_URL")
                .unwrap_or_else(|_| DEFAULT_UPSTREAM.to_owned()),
            cache_ttl_secs: env::var("CACHE_TTL")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(86400),
        }
    }

    /// Returns the socket address for binding.
    #[must_use]
    pub fn listen_addr(&self) -> SocketAddr {
        format!("{}:{}", self.host, self.port)
            .parse()
            .expect("Invalid listen address")
    }

    /// Formats a tile URL from the template.
    #[must_use]
    pub fn tile_url(&self, x: u32, y: u32, z: u8) -> String {
        self.upstream_url
            .replace("{x}", &x.to_string())
            .replace("{y}", &y.to_string())
            .replace("{z}", &z.to_string())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_owned(),
            port: DEFAULT_PORT,
            cache_size: DEFAULT_CACHE_SIZE,
            upstream_url: DEFAULT_UPSTREAM.to_owned(),
            cache_ttl_secs: 86400,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_url_formatting() {
        let config = Config::default();
        let url = config.tile_url(618, 320, 10);
        assert_eq!(url, "https://tile.openstreetmap.org/10/618/320.png");
    }

    #[test]
    fn listen_addr() {
        let config = Config::default();
        let addr = config.listen_addr();
        assert_eq!(addr.port(), 8080);
    }
}
