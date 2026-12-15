use std::any::Any;
use std::sync::{Arc, Mutex};

use identity_application::repository::UserRepository;
use identity_application::repository::{PersistenceManager, PersistenceSession, PersistenceSessionBackend};
use identity_application::usecase::{AddUserIn, AddUserUseCase, UseCase};
use identity_domain::aggregate::User;
use identity_domain::gateway::PasswordGateway;
use identity_domain::valueobject::Username;

struct FakeSession;

impl PersistenceSessionBackend for FakeSession {
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

struct FakePersistenceManager;

impl PersistenceManager for FakePersistenceManager {
    fn begin(&self) -> PersistenceSession {
        PersistenceSession::new(Box::new(FakeSession))
    }

    fn commit(&self, _: PersistenceSession) {}

    fn rollback(&self, _: PersistenceSession) {}
}

struct FakePasswordGateway;

impl PasswordGateway for FakePasswordGateway {
    fn hash_password(&self, password: &str) -> Result<String, String> {
        Ok(format!("hashed:{password}"))
    }

    fn verify_password(&self, _: &str, _: &str) -> Result<bool, String> {
        Ok(false)
    }
}

#[derive(Default)]
struct FakeUserRepository {
    saved: Mutex<Option<User>>,
}

impl UserRepository for FakeUserRepository {
    fn exists_by_id(&self, _: &mut PersistenceSession, _: &str) -> bool {
        false
    }

    fn find_all(&self, _: &mut PersistenceSession) -> Vec<User> {
        vec![]
    }

    fn find_by_username(&self, _: &mut PersistenceSession, _: &Username) -> Option<User> {
        None
    }

    fn save(&self, _: &mut PersistenceSession, user: User) -> Result<(), String> {
        *self.saved.lock().unwrap() = Some(user);
        Ok(())
    }
}

#[test]
fn adds_user_with_a_hashed_password() {
    let repository = Arc::new(FakeUserRepository::default());
    let use_case =
        AddUserUseCase::new(Arc::new(FakePersistenceManager), repository.clone(), Arc::new(FakePasswordGateway));

    let output = use_case
        .execute(AddUserIn {
            first_name: "Alice".to_string(),
            last_name: "Example".to_string(),
            username: Username::from_str("alice").unwrap(),
            password: "secret".to_string(),
        })
        .unwrap();

    let saved = repository.saved.lock().unwrap();
    let saved = saved.as_ref().unwrap();
    assert_eq!(output.id, saved.id);
    assert_eq!(output.username, "ALICE");
    assert_eq!(saved.username, "ALICE");
    assert_eq!(saved.password, "hashed:secret");
}
