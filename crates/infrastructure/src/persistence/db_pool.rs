use diesel::r2d2::ConnectionManager;
use r2d2::Pool;

use crate::persistence::db_configuration::DatabaseConfig;
use crate::persistence::{DbConnection, DbPool};

/// Initialises and configures an `r2d2` connection pool from a database URL.
///
/// Adapte automatiquement la taille maximale du pool selon le mode de stockage :
/// * **SQLite en mémoire (`":memory:"`)** : limite le pool à **1 connection** afin d'éviter
///   que la fermeture d'une connection ne détruise la base éphémère en mémoire.
/// * **Autres moteurs (PostgreSQL, SQLite sur fichier)** : configure une taille maximale de **10 connections**.
///
/// # Arguments
///
/// * `database_url` - Chaîne de connection au SGBD (ex. `"postgres://user:pass@localhost/db"`,
///   `"./dev.db"` ou `":memory:"`).
///
/// # Panics
///
/// Provoque un *panic* si le pool ne peut pas être construit ou si la connection initiale
/// à la base de data échoue.
pub fn initialize_db_pool(db_config: &DatabaseConfig) -> DbPool {
    let manager = ConnectionManager::<DbConnection>::new(db_config.url.as_str());

    // Pour SQLite en mémoire partagée, évitez que le pool ferme la dernière connection
    let max_size = if db_config.url == ":memory:" { 1 } else { db_config.pool.max_size };

    Pool::builder()
        .connection_timeout(db_config.pool.connection_timeout)
        .idle_timeout(Some(db_config.pool.idle_timeout))
        .max_lifetime(Some(db_config.pool.max_lifetime))
        .min_idle(Some(db_config.pool.min_idle.min(max_size)))
        .max_size(max_size)
        .build(manager)
        .expect("Unable to create the connection pool")
}
