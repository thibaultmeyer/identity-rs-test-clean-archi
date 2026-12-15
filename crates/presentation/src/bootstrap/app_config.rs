use std::num::NonZeroUsize;

use config::{Config, ConfigError, Environment, File};
use identity_infrastructure::persistence::db_configuration::DatabaseConfig;
use serde::Deserialize;

/// Parameters du serveur HTTP.
#[derive(Debug, Deserialize)]
pub struct HttpConfig {
    /// Number of threads dedicated to non-blocking asynchronous tasks (event loop and I/O).
    ///
    /// These threads handle network connection acceptance, Axum HTTP routing and
    /// `Future` execution. They must never execute blocking code.
    #[serde(default = "default_worker_threads")]
    pub worker_threads: usize,

    /// Maximum number of threads allocated to the blocking-operations pool (`spawn_blocking`).
    ///
    /// This elastic pool creates threads on demand to absorb synchronous calls
    /// (file access, C/FFI libraries and CPU calculations) without blocking `worker_threads`.
    /// Idle threads are released automatically after a short delay (10 seconds by default).
    #[serde(default = "default_max_blocking_threads")]
    pub max_blocking_threads: usize,
}

/// Configuration racine de l'application.
#[derive(Debug, Deserialize)]
pub struct AppConfig {
    /// Configuration relative à la base de data et à son pool de connections.
    pub database: DatabaseConfig,
    /// Configuration du serveur HTTP et de son runtime Tokio.
    #[serde(default = "default_http_config")]
    pub http: HttpConfig,
}

fn default_http_config() -> HttpConfig {
    HttpConfig { worker_threads: default_worker_threads(), max_blocking_threads: default_max_blocking_threads() }
}

fn default_worker_threads() -> usize {
    std::thread::available_parallelism().map(NonZeroUsize::get).unwrap_or(1)
}

fn default_max_blocking_threads() -> usize {
    512
}

impl AppConfig {
    pub fn new() -> Result<Self, ConfigError> {
        let mut config_builder = Config::builder();

        // Charge depuis des fichiers TOML
        config_builder = config_builder.add_source(File::with_name("config").required(false));
        #[cfg(debug_assertions)]
        {
            config_builder = config_builder.add_source(File::with_name("config.local").required(false));
        }

        let config = config_builder
            // Surcharge depuis les variables d'environnement (ex., APP__DEBUG=true, APP__DATABASE__URL=xxx)
            .add_source(Environment::with_prefix("APP").separator("__").list_separator(","))
            // Build
            .build()?;

        config.try_deserialize()
    }
}
