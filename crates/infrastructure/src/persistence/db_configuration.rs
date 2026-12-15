use std::time::Duration;

use serde::Deserialize;

/// Configuration du pool de connections à la base de data.
///
/// Tous les champs sont optionnels lors de la désérialisation et utilisent
/// des valeurs par défaut adaptées à un usage standard.
///
/// # Exemple TOML
///
/// ```toml
/// [database.pool]
/// connection_timeout = { secs = 30, nanos = 0 }
/// idle_timeout = { secs = 600, nanos = 0 }
/// max_lifetime = { secs = 1800, nanos = 0 }
/// max_size = 50
/// min_idle = 5
/// ```
#[derive(Debug, Deserialize)]
pub struct DatabasePoolConfig {
    /// Delay maximal d'attente pour établir une nouvelle connection avant d'échouer.
    ///
    /// **Par défaut :** `30 secondes`.
    #[serde(default = "default_connection_timeout")]
    pub connection_timeout: Duration,

    /// Duration maximale pendant laquelle une connection inactive est conservée dans le pool
    /// avant d'être fermée.
    ///
    /// **Par défaut :** `10 minutes`.
    #[serde(default = "default_pool_idle_timeout")]
    pub idle_timeout: Duration,

    /// Duration de vie maximale d'une connection dans le pool, qu'elle soit active ou inactive.
    ///
    /// **Par défaut :** `30 minutes`.
    #[serde(default = "default_pool_max_lifetime")]
    pub max_lifetime: Duration,

    /// Maximum number de connections simultanées gérées par le pool.
    ///
    /// **Par défaut :** `50`.
    #[serde(default = "default_pool_max_size")]
    pub max_size: u32,

    /// Minimum number de connections inactives maintenues ouvertes en permanence par le pool.
    ///
    /// **Par défaut :** `5`.
    #[serde(default = "default_pool_min_idle")]
    pub min_idle: u32,
}

fn default_connection_timeout() -> Duration {
    Duration::from_secs(30)
}

fn default_pool_idle_timeout() -> Duration {
    Duration::from_mins(10)
}

fn default_pool_max_lifetime() -> Duration {
    Duration::from_mins(30)
}

fn default_pool_max_size() -> u32 {
    50
}

fn default_pool_min_idle() -> u32 {
    5
}

/// Configuration générale de la base de data.
///
/// # Exemple TOML
///
/// ```toml
/// [database]
/// url = "postgres://user:password@localhost:5432/mydb"
/// ```
#[derive(Debug, Deserialize)]
pub struct DatabaseConfig {
    /// URL de connection à la base de data (ex: `postgres://user:pass@host:5432/db`).
    pub url: String,

    /// Parameters du pool de connections.
    ///
    /// Si la section `[database.pool]` est omise dans la configuration,
    /// les valeurs par défaut de [`DatabasePoolConfig`] sont appliquées.
    #[serde(default = "default_pool")]
    pub pool: DatabasePoolConfig,
}

fn default_pool() -> DatabasePoolConfig {
    DatabasePoolConfig {
        connection_timeout: default_connection_timeout(),
        idle_timeout: default_pool_idle_timeout(),
        max_lifetime: default_pool_max_lifetime(),
        max_size: default_pool_max_size(),
        min_idle: default_pool_min_idle(),
    }
}
