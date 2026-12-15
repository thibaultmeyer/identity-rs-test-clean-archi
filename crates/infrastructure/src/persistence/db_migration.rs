use std::io;
use std::io::Write;

use diesel::backend::Backend;
use diesel::prelude::*;
use diesel::sql_query;
use diesel::sql_types::Text;
use diesel_migrations::{EmbeddedMigrations, HarnessWithOutput, MigrationHarness, embed_migrations};
use tracing::{error, info};

use crate::persistence::DbConnection;

/// Migrations SQL PostgreSQL embarquées dans le binaire à la compilation.
///
/// Le chemin est résolu relativement à la racine du crate (`CARGO_MANIFEST_DIR`).
const PG_MIGRATIONS: EmbeddedMigrations = embed_migrations!("src/persistence/migrations/postgresql");

/// Migrations SQL SQLite embarquées dans le binaire à la compilation.
///
/// Utilisé principalement pour les environnements de développement local ou les tests d'intégration.
const SQLITE_MIGRATIONS: EmbeddedMigrations = embed_migrations!("src/persistence/migrations/sqlite");

/// Executes toutes les migrations SQL en attente sur la connection fournie.
///
/// Sélectionne automatiquement le jeu de migrations correspondant au moteur actif
/// dans [`DbConnection`] (PostgreSQL ou SQLite) et affiche la progression dans la sortie standard.
///
/// # Arguments
///
/// * `conn` - Reference mutable vers une [`DbConnection`] active.
///
/// # Panics
///
/// Provoque un *panic* si l'application d'une migration échoue (ex. error de syntaxe SQL,
/// conflit de version ou perte de connection), empêchant ainsi l'application de démarrer
/// sur un schéma de base de data incohérent.
pub fn migrate_database(conn: &mut DbConnection) {
    let schema_name = get_active_schema(conn);
    match conn {
        DbConnection::Postgresql(pg_conn) => {
            run_migrations(pg_conn, PG_MIGRATIONS, "PostgreSQL", &schema_name);
        }
        DbConnection::Sqlite(sqlite_conn) => {
            run_migrations(sqlite_conn, SQLITE_MIGRATIONS, "SQLite", &schema_name);
        }
    }
}

/// Adaptateur permettant de rediriger les sorties `std::io::Write` (comme celles de Diesel)
/// vers le logger structuré `tracing::info!`.
struct TracingWriter;

impl Write for TracingWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let msg = String::from_utf8_lossy(buf);
        let trimmed = msg.trim();

        // Évite de logger les retours à la ligne vides envoyés par Diesel
        if !trimmed.is_empty() && !trimmed.contains("Running migration") {
            info!("{trimmed}");
        }

        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Executes les migrations Diesel en attente et affiche un suivi détaillé façon Flyway.
///
/// Cette fonction exécute toutes les migrations embarquées qui n'ont pas encore été appliquées
/// sur la connection fournie, redirige le détail des operations vers la sortie standard (`stdout`),
/// puis affiche un bilan indiquant si le schéma était déjà à jour ou le number de migrations appliquées.
///
/// # Arguments
///
/// * `conn` - Une reference mutable vers la connection à la base de data implémentant `MigrationHarness`.
/// * `migrations` - Les migrations embarquées dans le binaire (générées via `embed_migrations!`).
/// * `db_name` - Le nom logique de la base de data (utilisé uniquement pour l'affichage des logs).
/// * `schema_name` - Le nom du schéma cible (utilisé seulement pour l'affichage des logs).
///
/// # Panics
///
/// Déclenche un `panic!` si l'exécution d'une migration échoue.
fn run_migrations<C, DB>(conn: &mut C, migrations: EmbeddedMigrations, db_name: &str, schema_name: &str)
where
    DB: Backend,
    C: MigrationHarness<DB>,
{
    info!("Migrating schema \"{schema_name}\" ({db_name})...");
    let applied_migration = HarnessWithOutput::new(conn, TracingWriter)
        .run_pending_migrations(migrations)
        .unwrap_or_else(|err| {
            error!("{err}");
            panic!("Can't migrate schema \"{schema_name}\" ({db_name})")
        })
        .len();

    if applied_migration == 0 {
        info!("Schema \"{schema_name}\" is up to date. No migration necessary");
    } else {
        let label = if applied_migration == 1 { "migration" } else { "migrations" };
        info!("Successfully applied {applied_migration} {label} to schema \"{schema_name}\"");
    }
}

/// Structure intermédiaire utilisée par Diesel pour désérialiser le result
/// d'une requête SQL brute renvoyant le nom d'un schéma.
#[derive(QueryableByName)]
struct SchemaName {
    #[diesel(sql_type = Text)]
    name: String,
}

/// Retrieves le nom du schéma actif pour la connection à la base de data fournie.
///
/// # Comportement selon le SGBD
///
/// * **PostgreSQL** : Executes la requête `SELECT current_schema()`. Returns `"unknown"` si la requête échoue.
/// * **SQLite** : Returns systématiquement `"main"`, qui correspond au schéma par défaut de SQLite.
///
/// # Arguments
///
/// * `conn` - Une reference mutable vers l'énumération `DbConnection`.
fn get_active_schema(conn: &mut DbConnection) -> String {
    match conn {
        DbConnection::Postgresql(pg_conn) => sql_query("SELECT current_schema() AS name")
            .get_result::<SchemaName>(pg_conn)
            .map(|res| res.name)
            .unwrap_or_else(|_| "unknown".to_string()),
        DbConnection::Sqlite(_) => "main".to_string(),
    }
}
