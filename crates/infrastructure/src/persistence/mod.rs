//! Module de gestion de la persistance et des connections à la base de data.
//!
//! Ce module fait partie de la couche `infrastructure::outbound` et abstrait
//! le moteur de base de data sous-jacent (PostgreSQL ou SQLite) grâce à
//! [`diesel::MultiConnection`].

use diesel::r2d2::ConnectionManager;
use diesel::{PgConnection, SqliteConnection};
use r2d2::{Pool, PooledConnection};

pub mod db_configuration;
pub mod db_migration;
pub mod db_pool;
pub mod diesel_persistence_session;
pub mod models;
pub mod schema;

/// Alias de type representing un pool de connections thread-safe géré par `r2d2`.
///
/// À instancier au démarrage de l'application (dans le *Composition Root*) et à
/// injecter dans les repositories concrêts.
pub type DbPool = Pool<ConnectionManager<DbConnection>>;

/// Alias de type representing une connection individuelle extraite du [`DbPool`].
///
/// La connection est automatiquement restituée au pool lorsqu'elle sort de la portée (*drop*).
pub type DbPooledConnection = PooledConnection<ConnectionManager<DbConnection>>;

/// Abstraction multi-moteurs permettant de supporter plusieurs SGBD avec un même code Diesel.
///
/// Permet notamment d'utiliser PostgreSQL en production et SQLite (en mémoire ou fichier)
/// pour les tests d'intégration ou le développement local.
#[derive(diesel::MultiConnection)]
pub enum DbConnection {
    /// Connection active vers une base de data PostgreSQL.
    Postgresql(PgConnection),
    /// Connection active vers une base de data SQLite.
    Sqlite(SqliteConnection),
}
