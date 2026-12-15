use std::any::Any;

use diesel::connection::TransactionManager;
use diesel::r2d2::PoolTransactionManager;
use identity_application::repository::{PersistenceManager, PersistenceSession, PersistenceSessionBackend};

use crate::persistence::{DbConnection, DbPool, DbPooledConnection};

/// Manager de transactions basé sur Diesel et un pool de connections (`r2d2`).
///
/// Implémente [`PersistenceManager`] pour piloter le cycle de vie des transactions
/// SQL depuis la couche applicative.
pub struct DieselPersistenceManager {
    db_pool: DbPool,
}

impl DieselPersistenceManager {
    /// Creates un nouveau manager de transactions à partir d'un [`DbPool`].
    pub fn new(db_pool: DbPool) -> Self {
        Self { db_pool }
    }
}

/// Implémentation concrète d'une session de persistance pour Diesel.
///
/// Encapsulates une connection issue du pool ([`DbPooledConnection`]) sur laquelle
/// une transaction est active.
pub struct DieselPersistenceSession {
    /// La connection dédiée à la session en cours (transaction ou non).
    pub db_connection: DbPooledConnection,
}

/// Trait d'extension interne permettant d'extraire la connection Diesel d'une
/// [`PersistenceSession`] générique.
pub(crate) trait DieselSessionExt {
    /// Convertit le backend de la session vers [`DieselPersistenceSession`] et
    /// retourne une reference mutable vers la connection sous-jacente.
    ///
    /// # Panics
    ///
    /// Panique si la [`PersistenceSession`] n'encapsule pas un backend de type
    /// [`DieselPersistenceSession`].
    fn as_diesel_conn(&mut self) -> &mut DbPooledConnection;
}

impl DieselSessionExt for PersistenceSession {
    fn as_diesel_conn(&mut self) -> &mut DbPooledConnection {
        &mut self
            .backend_mut()
            .as_any_mut()
            .downcast_mut::<DieselPersistenceSession>()
            .expect("Invalid session type")
            .db_connection
    }
}

impl PersistenceSessionBackend for DieselPersistenceSession {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

impl PersistenceManager for DieselPersistenceManager {
    fn begin(&self) -> PersistenceSession {
        let mut tx_conn = self.db_pool.get().unwrap();
        PoolTransactionManager::<DbConnection>::begin_transaction(&mut tx_conn).unwrap();

        let backend = Box::new(DieselPersistenceSession { db_connection: tx_conn });
        PersistenceSession::new(backend)
    }

    fn commit(&self, mut session: PersistenceSession) {
        PoolTransactionManager::<DbConnection>::commit_transaction(session.as_diesel_conn()).unwrap();
    }

    fn rollback(&self, mut session: PersistenceSession) {
        PoolTransactionManager::<DbConnection>::rollback_transaction(session.as_diesel_conn()).unwrap();
    }
}
