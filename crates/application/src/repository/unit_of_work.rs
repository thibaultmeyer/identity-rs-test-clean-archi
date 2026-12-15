use std::any::Any;
use std::panic;
use std::panic::AssertUnwindSafe;

/// Trait interne implémenté par la couche d'infrastructure pour représenter
/// l'état technique d'une session de persistance.
///
/// L'héritage de [`Any`] permet à l'infrastructure de retrouver le type concret
/// sous-jacent (via un *downcast*) lors de l'exécution des requêtes ou de la
/// gestion des transactions.
pub trait PersistenceSessionBackend: Any {
    /// Returns une reference mutable vers le trait [`Any`] afin de permettre
    /// à l'infrastructure de convertir ce backend vers son type concret.
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Représente une session de persistance active utilisée à travers tout le domaine.
///
/// Cette structure encapsule de manière opaque l'implémentation technique
/// ([`PersistenceSessionBackend`]), permettant de faire transiter le contexte
/// transactionnel dans les services applicatifs sans exposer les détails de
/// l'infrastructure.
pub struct PersistenceSession {
    /// L'implémentation sous-jacente fournie par l'infrastructure.
    backend: Box<dyn PersistenceSessionBackend>,
}

impl PersistenceSession {
    /// Creates une nouvelle [`PersistenceSession`].
    pub fn new(backend: Box<dyn PersistenceSessionBackend>) -> Self {
        Self { backend }
    }

    /// Retrieves une reference mutable vers le [`PersistenceSessionBackend`] encapsulé.
    pub fn backend_mut(&mut self) -> &mut dyn PersistenceSessionBackend {
        self.backend.as_mut()
    }
}

/// Manager du cycle de vie des sessions et transactions de persistance.
///
/// Définit le contrat permettant d'ouvrir, valider ou annuler une unité de travail
/// (*Unit of Work*) au sein du domaine.
pub trait PersistenceManager {
    /// Démarre et retourne une nouvelle [`PersistenceSession`].
    fn begin(&self) -> PersistenceSession;

    /// Validates et persiste définitivement l'ensemble des operations effectuées
    /// durant la `session`.
    fn commit(&self, session: PersistenceSession);

    /// Cancels toutes les modifications en cours associées à la `session`.
    fn rollback(&self, session: PersistenceSession);
}

/// Méthodes utilitaires d'exécution transactionnelle pour tout [`PersistenceManager`].
///
/// Ce trait d'extension fournit des abstractions de haut niveau permettant d'encapsuler
/// automatiquement le cycle de vie d'une [`PersistenceSession`] (`begin`, `commit`, `rollback`),
/// y compris sur des objets dynamiques (`dyn PersistenceManager`).
pub trait PersistenceManagerExt: PersistenceManager {
    /// Executes `function` au sein d'une unité de travail (*Unit of Work*) transactionnelle.
    ///
    /// Ouvre une nouvelle [`PersistenceSession`], exécute la closure fournie, puis valide
    /// définitivement les changements via [`PersistenceManager::commit`].
    ///
    /// # Panics
    ///
    /// Si `function` déclenche un `panic!`, la transaction est automatiquement annulée via
    /// [`PersistenceManager::rollback`] avant que le panic ne soit propagé à l'appelant.
    fn unit_of_work<F, R>(&self, function: F) -> R
    where
        F: FnOnce(&mut PersistenceSession) -> R,
    {
        let mut session = self.begin();
        match panic::catch_unwind(AssertUnwindSafe(|| function(&mut session))) {
            Ok(result) => {
                self.commit(session);
                result
            }
            Err(payload) => {
                self.rollback(session);
                panic::resume_unwind(payload);
            }
        }
    }

    /// Executes `function` au sein d'une unité de travail faillible retournant un [`Result`].
    ///
    /// Ouvre une nouvelle [`PersistenceSession`] et exécute la closure fournie :
    /// * Si `function` retourne [`Ok(valeur)`], la transaction est validée via
    ///   [`PersistenceManager::commit`] et `Ok(valeur)` est retourné.
    /// * Si `function` retourne [`Err(error)`], la transaction est annulée via
    ///   [`PersistenceManager::rollback`] et `Err(error)` est propagé.
    ///
    /// # Errors
    ///
    /// Returns l'error `E` produite par `function` après avoir effectué le rollback de la session.
    ///
    /// # Panics
    ///
    /// Si `function` déclenche un `panic!`, la transaction est automatiquement annulée via
    /// [`PersistenceManager::rollback`] avant que le panic ne soit propagé à l'appelant.
    fn try_unit_of_work<F, R, E>(&self, function: F) -> Result<R, E>
    where
        F: FnOnce(&mut PersistenceSession) -> Result<R, E>,
    {
        let mut session = self.begin();
        match panic::catch_unwind(AssertUnwindSafe(|| function(&mut session))) {
            Ok(Ok(valeur)) => {
                self.commit(session);
                Ok(valeur)
            }
            Ok(Err(error)) => {
                self.rollback(session);
                Err(error)
            }
            Err(payload) => {
                self.rollback(session);
                panic::resume_unwind(payload);
            }
        }
    }
}

impl<T: PersistenceManager + ?Sized> PersistenceManagerExt for T {}
