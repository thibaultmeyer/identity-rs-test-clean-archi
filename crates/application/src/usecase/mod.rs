mod add_user_usecase;
mod authenticate_user_usecase;
pub mod list_users_usecase;

pub use add_user_usecase::{AddUserIn, AddUserOut, AddUserUseCase};
pub use authenticate_user_usecase::{AuthenticateUserIn, AuthenticateUserOut, AuthenticateUserUseCase};

/// Standardised result alias for use-case execution.
///
/// Encapsulates the business return value on success (`T`) or an explicit message
/// describing a business or technical failure (`String`).
pub type UseCaseResult<T> = Result<T, String>;

/// Generic contract representing a business use case (Hexagonal Architecture).
///
/// Defines the single entry point for an application feature, isolating business
/// rules from infrastructure and presentation concerns (REST API, CLI, events, and so on).
pub trait UseCase {
    /// Input structure required to execute the use case.
    type In;
    /// Result structure produced by the use case on success.
    type Out;
    /// Business or application error type that may occur during processing.
    type Error;

    /// Executes the business scenario using the supplied data.
    ///
    /// # Arguments
    /// * `input` - Validated or raw input parameters required for processing.
    ///
    /// # Errors
    /// Returns an instance of [`Self::Error`] if a business rule is not satisfied
    /// or an external dependency (persistence or gateway) fails.
    fn execute(&self, input: Self::In) -> Result<Self::Out, Self::Error>;
}
