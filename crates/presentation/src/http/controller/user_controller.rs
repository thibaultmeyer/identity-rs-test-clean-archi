use std::sync::Arc;

use axum::Router;
use axum::extract::{Json, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use identity_application::usecase::list_users_usecase::{ListUsersUseCase, UserOut};
use identity_application::usecase::{AddUserIn, AddUserUseCase, UseCase};
use identity_domain::valueobject::Username;
use serde::{Deserialize, Serialize};

use crate::http::blocking_handler;

pub struct UserController {
    list_use_case: Arc<ListUsersUseCase>,
    add_use_case: Arc<AddUserUseCase>,
}

#[derive(Deserialize)]
struct AddUserRequest {
    first_name: String,
    last_name: String,
    username: String,
    password: String,
}

#[derive(Serialize)]
struct UserResponse {
    id: String,
    first_name: String,
    last_name: String,
    username: String,
}

#[derive(Serialize)]
struct ListUserResponse {
    users: Vec<UserResponse>,
}

#[derive(Serialize)]
struct AddUserResponse {
    id: String,
    username: String,
}

impl From<UserOut> for UserResponse {
    fn from(value: UserOut) -> Self {
        UserResponse {
            id: value.id,
            first_name: value.first_name,
            last_name: value.last_name,
            username: value.username,
        }
    }
}

impl UserController {
    pub fn new(list_use_case: Arc<ListUsersUseCase>, add_use_case: Arc<AddUserUseCase>) -> Arc<Self> {
        Arc::new(Self { list_use_case, add_use_case })
    }

    pub fn register(self: &Arc<Self>) -> Router {
        Router::new()
            .route("/api/v1/users", get(blocking_handler(Self::list_users)).post(blocking_handler(Self::add_user)))
            .with_state(Arc::clone(self))
    }

    async fn list_users(State(owner): State<Arc<Self>>) -> Json<ListUserResponse> {
        let output = owner.list_use_case.execute(()).unwrap();

        Json(ListUserResponse { users: output.users.into_iter().map(UserResponse::from).collect() })
    }

    async fn add_user(
        State(owner): State<Arc<Self>>,
        Json(request): Json<AddUserRequest>,
    ) -> Result<impl IntoResponse, (StatusCode, String)> {
        let username =
            Username::from_string(request.username).map_err(|error| (StatusCode::BAD_REQUEST, error.to_string()))?;
        let input = AddUserIn {
            first_name: request.first_name,
            last_name: request.last_name,
            username,
            password: request.password,
        };
        let output = owner
            .add_use_case
            .execute(input)
            .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;

        Ok((StatusCode::CREATED, Json(AddUserResponse { id: output.id, username: output.username })))
    }
}
