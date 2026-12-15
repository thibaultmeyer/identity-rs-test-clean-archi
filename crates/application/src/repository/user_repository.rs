use identity_domain::aggregate::User;
use identity_domain::valueobject::Username;

use crate::repository::PersistenceSession;

/// Repository for users.
pub trait UserRepository {
    /// Checks whether a user exists from their unique identifier.
    ///
    /// # Arguments
    ///
    /// * `session` - Session de persistance ou transaction active.
    /// * `id` - Unique identifier of the user being searched for.
    ///
    /// # Errors
    ///
    /// Returns an error if the storage-system query fails.
    fn exists_by_id(&self, session: &mut PersistenceSession, id: &str) -> bool;

    /// Retrieves the list of users.
    ///
    /// # Arguments
    ///
    /// * `session` - Session de persistance ou transaction active.
    ///
    /// # Returns
    ///
    /// Returns a `Vec<User>` containing the users found, or an empty vector if no result matches.
    fn find_all(&self, session: &mut PersistenceSession) -> Vec<User>;

    /// Searches for a user by username.
    ///
    /// # Arguments
    ///
    /// * `session` - Session de persistance ou transaction active.
    /// * `username` - Username being searched for.
    ///
    /// # Returns
    ///
    /// Returns `Some(User)` when a match is found, or `None` otherwise.
    fn find_by_username(&self, session: &mut PersistenceSession, username: &Username) -> Option<User>;

    /// Persists a new user.
    ///
    /// # Arguments
    ///
    /// * `session` - Session de persistance ou transaction active.
    /// * `user` - User to save.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` when the save succeeds.
    ///
    /// # Errors
    ///
    /// Returns an error if the addition fails.
    fn save(&self, session: &mut PersistenceSession, user: User) -> Result<(), String>;
}
