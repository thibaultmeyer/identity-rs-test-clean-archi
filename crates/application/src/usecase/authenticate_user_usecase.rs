use std::sync::Arc;

use identity_domain::gateway::PasswordGateway;
use identity_domain::valueobject::Username;
use tracing::{info, warn};

use crate::repository::UserRepository;
use crate::repository::{PersistenceManager, PersistenceManagerExt};
use crate::usecase::UseCase;

/// Input data required to authenticate a user.
pub struct AuthenticateUserIn {
    /// Unique identifier of the user attempting to sign in.
    pub username: Username,
    /// Plain-text password supplied during the sign-in attempt.
    pub password: String,
}

/// Result of the authentication attempt.
pub struct AuthenticateUserOut {
    /// Indicates whether authentication succeeded (`true`) or failed (`false`).
    pub result: bool,
}

/// Business use case: authenticate a user.
///
/// Coordinates account existence checks and security credential validation
/// within a transaction.
///
/// Dependencies are injected as contracts (`dyn ... + Send + Sync`) to allow
/// safe use-case execution in a multithreaded context.
pub struct AuthenticateUserUseCase {
    persistence_manager: Arc<dyn PersistenceManager + Send + Sync>,
    user_repository: Arc<dyn UserRepository + Send + Sync>,
    password_gateway: Arc<dyn PasswordGateway + Send + Sync>,
}

impl AuthenticateUserUseCase {
    /// Initialisess a new authentication-use-case instance.
    ///
    /// # Arguments
    /// * `persistence_manager` - Transaction lifecycle manager.
    /// * `user_repository` - Data-access port for users.
    /// * `password_gateway` - Port for cryptographic password verification.
    pub fn new(
        persistence_manager: Arc<dyn PersistenceManager + Send + Sync>,
        user_repository: Arc<dyn UserRepository + Send + Sync>,
        password_gateway: Arc<dyn PasswordGateway + Send + Sync>,
    ) -> Self {
        Self { persistence_manager, user_repository, password_gateway }
    }
}

impl UseCase for AuthenticateUserUseCase {
    type In = AuthenticateUserIn;
    type Out = AuthenticateUserOut;
    type Error = String;

    fn execute(&self, input: Self::In) -> Result<Self::Out, Self::Error> {
        let user = self
            .persistence_manager
            .unit_of_work(|session| self.user_repository.find_by_username(session, &input.username));

        if let Some(user) = user {
            let result = self.password_gateway.verify_password(&input.password, &user.password)?;
            if result {
                info!("User \"{}\" authenticated successfully", input.username);
            } else {
                warn!("Incorrect password pour l'user \"{}\"", input.username);
            }
            Ok(AuthenticateUserOut { result })
        } else {
            Ok(AuthenticateUserOut { result: false })
        }
    }
}
