use std::sync::Arc;

use identity_application::repository::PersistenceManager;
use identity_application::repository::UserRepository;
use identity_application::usecase::list_users_usecase::ListUsersUseCase;
use identity_application::usecase::{AddUserUseCase, AuthenticateUserUseCase};
use identity_domain::gateway::PasswordGateway;
use identity_infrastructure::gateway::BcryptPasswordGateway;
use identity_infrastructure::persistence::DbPool;
use identity_infrastructure::persistence::diesel_persistence_session::DieselPersistenceManager;
use identity_infrastructure::repository::DieselUserRepository;

/// Container for the application's external gateways.
///
/// Implementations are wrapped in `Arc` values with `Send + Sync` bounds
/// to allow safe sharing across threads and asynchronous tasks.
pub(crate) struct AppComponentGateway {
    pub password_gateway: Arc<dyn PasswordGateway + Send + Sync>,
}

/// Container for the data-access repositories.
pub(crate) struct AppComponentRepository {
    pub user_repository: Arc<dyn UserRepository + Send + Sync>,
}

/// Container for the application's business use cases.
pub(crate) struct AppComponentUseCase {
    pub add_user: Arc<AddUserUseCase>,
    pub authenticate_user: Arc<AuthenticateUserUseCase>,
    pub list_users: Arc<ListUsersUseCase>,
}

/// Root container that centralises all application components and dependencies.
///
/// This structure acts as a dependency-injection (DI) registry that can be shared
/// by the application's controllers and routes.
#[allow(dead_code)]
pub(crate) struct AppComponents {
    /// External gateways.
    pub gateway: AppComponentGateway,
    /// Data repositories.
    pub repository: AppComponentRepository,
    /// Business use cases.
    pub use_case: AppComponentUseCase,
    /// Database transaction and persistence manager.
    pub persistence_manager: Arc<dyn PersistenceManager + Send + Sync>,
}

/// Initialisess and assembles the application's complete dependency tree.
///
/// Instantiates the concrete implementations (Diesel, Bcrypt, and so on) and injects
/// their shared references (`Arc`) into the use cases.
///
/// # Arguments
///
/// * `db_pool` - Database connection pool used by the persistence manager.
///
/// # Returns
///
/// A fully initialised [`AppComponents`] instance.
pub(crate) fn instantiate_components(db_pool: DbPool) -> AppComponents {
    let persistence_manager: Arc<dyn PersistenceManager + Send + Sync> =
        Arc::new(DieselPersistenceManager::new(db_pool));

    let gateway = AppComponentGateway { password_gateway: Arc::new(BcryptPasswordGateway::new()) };
    let repository = AppComponentRepository { user_repository: Arc::new(DieselUserRepository::new()) };
    let use_case = AppComponentUseCase {
        add_user: Arc::new(AddUserUseCase::new(
            Arc::clone(&persistence_manager),
            Arc::clone(&repository.user_repository),
            Arc::clone(&gateway.password_gateway),
        )),
        authenticate_user: Arc::new(AuthenticateUserUseCase::new(
            Arc::clone(&persistence_manager),
            Arc::clone(&repository.user_repository),
            Arc::clone(&gateway.password_gateway),
        )),
        list_users: Arc::new(ListUsersUseCase::new(
            Arc::clone(&persistence_manager),
            Arc::clone(&repository.user_repository),
        )),
    };

    AppComponents { gateway, repository, use_case, persistence_manager }
}
