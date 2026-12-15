use chrono::NaiveDateTime;

pub struct User {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub password: String,
    pub created_at: NaiveDateTime,
}
