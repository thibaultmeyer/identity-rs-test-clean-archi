use diesel::dsl::exists;
use diesel::prelude::*;
use diesel::{QueryDsl, RunQueryDsl, insert_into, select};
use identity_application::repository::PersistenceSession;
use identity_application::repository::UserRepository;
use identity_domain::aggregate::User;
use identity_domain::valueobject::Username;

use crate::persistence::diesel_persistence_session::DieselSessionExt;
use crate::persistence::models::UserModel;
use crate::persistence::schema::user_table::dsl;
use crate::persistence::schema::user_table::dsl::user_table;

pub struct DieselUserRepository {}

impl DieselUserRepository {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for DieselUserRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl From<UserModel> for User {
    fn from(value: UserModel) -> Self {
        User {
            id: value.id,
            first_name: value.first_name,
            last_name: value.last_name,
            username: value.username,
            password: value.password,
            created_at: value.created_at,
        }
    }
}

impl From<User> for UserModel {
    fn from(value: User) -> Self {
        UserModel {
            id: value.id,
            first_name: value.first_name,
            last_name: value.last_name,
            username: value.username,
            password: value.password,
            created_at: value.created_at,
        }
    }
}

impl UserRepository for DieselUserRepository {
    fn exists_by_id(&self, session: &mut PersistenceSession, id: &str) -> bool {
        let conn = session.as_diesel_conn();

        select(exists(user_table.filter(dsl::id.eq(&id))))
            .get_result(conn)
            .unwrap_or(false)
    }

    fn find_all(&self, session: &mut PersistenceSession) -> Vec<User> {
        let conn = session.as_diesel_conn();
        let models = user_table.select(UserModel::as_select()).get_results(conn).unwrap();

        models.into_iter().map(User::from).collect()
    }

    fn find_by_username(&self, session: &mut PersistenceSession, username: &Username) -> Option<User> {
        let conn = session.as_diesel_conn();

        let model = user_table
            .select(UserModel::as_select())
            .filter(dsl::username.eq(&username.value))
            .first(conn);

        if let Ok(model) = model { Some(User::from(model)) } else { None }
    }

    fn save(&self, session: &mut PersistenceSession, user: User) -> Result<(), String> {
        let conn = session.as_diesel_conn();

        insert_into(user_table)
            .values(UserModel::from(user))
            .execute(conn)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
}
