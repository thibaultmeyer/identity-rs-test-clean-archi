use bcrypt::{DEFAULT_COST, hash, verify};
use identity_domain::gateway::PasswordGateway;

pub struct BcryptPasswordGateway {}

impl BcryptPasswordGateway {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for BcryptPasswordGateway {
    fn default() -> Self {
        Self::new()
    }
}

impl PasswordGateway for BcryptPasswordGateway {
    fn hash_password(&self, password: &str) -> Result<String, String> {
        hash(password, DEFAULT_COST).map_err(|e| e.to_string())
    }

    fn verify_password(&self, password: &str, hashed_password: &str) -> Result<bool, String> {
        verify(password, hashed_password).map_err(|e| e.to_string())
    }
}
