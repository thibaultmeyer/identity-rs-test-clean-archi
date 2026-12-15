use chrono::NaiveDateTime;
use diesel::prelude::*;

use crate::persistence::schema::user_table;

#[derive(Insertable, Queryable, Selectable)]
#[diesel(table_name = user_table)]
pub struct UserModel {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub password: String,
    pub created_at: NaiveDateTime,
}
