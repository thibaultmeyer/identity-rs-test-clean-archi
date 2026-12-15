use std::sync::Arc;

use axum::Router;
use axum::extract::{Json, State};
use axum::routing::post;
use identity_application::usecase::{AuthenticateUserIn, AuthenticateUserUseCase, UseCase};
use identity_domain::valueobject::Username;
use serde::{Deserialize, Serialize};

use crate::http::blocking_handler;

pub struct AuthenticationController {
    auth_use_case: Arc<AuthenticateUserUseCase>,
}

#[derive(Deserialize)]
struct AuthenticationRequest {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct AuthenticationResponse {
    resultat: bool,
}

impl AuthenticationController {
    pub fn new(auth_use_case: Arc<AuthenticateUserUseCase>) -> Arc<Self> {
        Arc::new(Self { auth_use_case })
    }

    pub fn register(self: &Arc<Self>) -> Router {
        Router::new()
            .route("/api/v1/authentication", post(blocking_handler(Self::authentication)))
            .with_state(Arc::clone(self))
    }

    async fn authentication(
        State(owner): State<Arc<Self>>,
        Json(request): Json<AuthenticationRequest>,
    ) -> Json<AuthenticationResponse> {
        let username = Username::from_string(request.username).unwrap();
        let input = AuthenticateUserIn { username, password: request.password };
        let output = owner.auth_use_case.execute(input).unwrap();

        Json(AuthenticationResponse { resultat: output.result })
    }
}
