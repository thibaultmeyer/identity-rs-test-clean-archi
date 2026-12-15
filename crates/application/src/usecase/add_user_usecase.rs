use std::sync::Arc;

use chrono::Utc;
use identity_domain::aggregate::User;
use identity_domain::gateway::PasswordGateway;
use identity_domain::valueobject::Username;
use uuid::Uuid;

use crate::repository::UserRepository;
use crate::repository::{PersistenceManager, PersistenceManagerExt};
use crate::usecase::UseCase;

/// Input data required to create a user.
pub struct AddUserIn {
    pub first_name: String,
    pub last_name: String,
    pub username: Username,
    pub password: String,
}

/// Result of creating a user.
pub struct AddUserOut {
    pub id: String,
    pub username: String,
}

/// Business use case: add a user.
///
/// Coordinates the addition of a user account.
///
/// Dependencies are injected as contracts (`dyn ... + Send + Sync`) to allow
/// safe use-case execution in a multithreaded context.
pub struct AddUserUseCase {
    persistence_manager: Arc<dyn PersistenceManager + Send + Sync>,
    user_repository: Arc<dyn UserRepository + Send + Sync>,
    password_gateway: Arc<dyn PasswordGateway + Send + Sync>,
}

impl AddUserUseCase {
    pub fn new(
        persistence_manager: Arc<dyn PersistenceManager + Send + Sync>,
        user_repository: Arc<dyn UserRepository + Send + Sync>,
        password_gateway: Arc<dyn PasswordGateway + Send + Sync>,
    ) -> Self {
        Self { persistence_manager, user_repository, password_gateway }
    }
}

impl UseCase for AddUserUseCase {
    type In = AddUserIn;
    type Out = AddUserOut;
    type Error = String;

    fn execute(&self, input: Self::In) -> Result<Self::Out, Self::Error> {
        let username = input.username;
        let username_value = username.value.clone();
        let password = self.password_gateway.hash_password(&input.password)?;
        let user = User {
            id: Uuid::new_v4().to_string(),
            first_name: input.first_name,
            last_name: input.last_name,
            username: username_value.clone(),
            password,
            created_at: Utc::now().naive_utc(),
        };
        let id = user.id.clone();

        self.persistence_manager.try_unit_of_work(|session| {
            if self.user_repository.find_by_username(session, &username).is_some() {
                return Err(format!("L'user \"{username}\" already exists"));
            }

            self.user_repository.save(session, user)
        })?;

        Ok(AddUserOut { id, username: username_value })
    }
}
