use std::sync::Arc;

use identity_domain::aggregate::User;

use crate::repository::UserRepository;
use crate::repository::{PersistenceManager, PersistenceManagerExt};
use crate::usecase::UseCase;

/// Un user issu du listage.
pub struct UserOut {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
}

/// Result du listage des comptes users.
pub struct ListUsersOut {
    pub users: Vec<UserOut>,
}

impl From<User> for UserOut {
    fn from(value: User) -> Self {
        UserOut { id: value.id, first_name: value.first_name, last_name: value.last_name, username: value.username }
    }
}

/// Business use case: list users.
///
/// Coordinates the listing of user accounts.
///
/// Dependencies are injected as contracts (`dyn ... + Send + Sync`) to allow
/// safe use-case execution in a multithreaded context.
pub struct ListUsersUseCase {
    persistence_manager: Arc<dyn PersistenceManager + Send + Sync>,
    user_repository: Arc<dyn UserRepository + Send + Sync>,
}

impl ListUsersUseCase {
    /// Initialises une nouvelle instance du cas d'utilisation de listage.
    ///
    /// # Arguments
    /// * `persistence_manager` - Manager du cycle de vie des transactions.
    /// * `user_repository` - Data-access port for users.
    pub fn new(
        persistence_manager: Arc<dyn PersistenceManager + Send + Sync>,
        user_repository: Arc<dyn UserRepository + Send + Sync>,
    ) -> Self {
        Self { persistence_manager, user_repository }
    }
}

impl UseCase for ListUsersUseCase {
    type In = ();
    type Out = ListUsersOut;
    type Error = String;

    fn execute(&self, _: Self::In) -> Result<Self::Out, Self::Error> {
        let users = self
            .persistence_manager
            .unit_of_work(|session| self.user_repository.find_all(session));

        Ok(ListUsersOut { users: users.into_iter().map(UserOut::from).collect() })
    }
}
