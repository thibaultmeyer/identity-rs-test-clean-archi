pub(crate) mod bootstrap;
pub(crate) mod http;

use std::panic;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{Json, Router, middleware};
use futures_util::FutureExt;
use identity_infrastructure::persistence::{db_migration, db_pool};
use serde::Serialize;
use tokio::signal;
use tokio_util::sync::CancellationToken;
use tracing::{info, info_span};
use tracing_subscriber::{EnvFilter, fmt};

use crate::bootstrap::app_components;
use crate::bootstrap::app_config::AppConfig;
use crate::http::controller::{AuthenticationController, UserController};

// Application entry point.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load the configuration.
    dotenvy::dotenv().ok();
    let settings = AppConfig::new().expect("Failed to load configuration");

    if settings.http.worker_threads == 0 {
        return Err("http.worker_threads must be greater than zero".into());
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .thread_name("tokio-rt")
        .worker_threads(settings.http.worker_threads)
        .max_blocking_threads(settings.http.max_blocking_threads)
        .enable_all()
        .build()?;
    runtime.block_on(run(settings))
}

async fn run(settings: AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    // Initialisation du tracing
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    fmt().with_env_filter(filter).with_target(false).init();

    let app_span = info_span!("app", service = env!("CARGO_BIN_NAME"), version = env!("CARGO_PKG_VERSION"));

    // Keep this context active until main() finishes.
    let _guard = app_span.enter();

    // Initialises the database.
    let db_pool = db_pool::initialize_db_pool(&settings.database);

    // Migrate the database.
    let mut conn = db_pool.get().expect("Unable to obtain a connection from the pool");
    db_migration::migrate_database(&mut conn);
    drop(conn);

    // Instantiate the application components (gateway, repository, use case, and so on).
    let app_components = app_components::instantiate_components(db_pool);

    // Create the shared graceful-shutdown token.
    let shutdown_token = CancellationToken::new();

    // OS signal listener task (Ctrl+C / SIGTERM).
    let signal_token = shutdown_token.clone();
    tokio::spawn(async move {
        shutdown_signal().await;
        info!("Shutdown signal received, shutting down...");
        signal_token.cancel();
    });

    // Start the HTTP server and Kafka consumer in parallel.
    // Register the controllers.
    let authentication_resource = AuthenticationController::new(Arc::clone(&app_components.use_case.authenticate_user));
    let user_resource = UserController::new(
        Arc::clone(&app_components.use_case.list_users),
        Arc::clone(&app_components.use_case.add_user),
    );
    let router = Router::new()
        .merge(authentication_resource.register())
        .merge(user_resource.register())
        .layer(middleware::from_fn(custom_catch_panic));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    info!("Listening on: {}", listener.local_addr()?);
    let http_handle = tokio::spawn(async {
        axum::serve(listener, router)
            .with_graceful_shutdown(shutdown_token.cancelled_owned())
            .await
            .unwrap()
    });
    // let kafka_handle = tokio::spawn(kafka::run_consumer(my_use_case.clone(), shutdown_token.clone()));

    // Wait for both tasks to finish cleanly.
    // let (http_res, kafka_res) = tokio::join!(http_handle, kafka_handle);
    // http_res??;
    // kafka_res??;
    let (http_res,) = tokio::join!(http_handle);
    http_res?;

    info!("Bye!");
    Ok(())
}

/// Listen for Ctrl+C (and SIGTERM on Linux/Docker).
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c().await.expect("Can't listen for Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Can't listen for SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

async fn custom_catch_panic(req: Request, next: Next) -> Response {
    // AssertUnwindSafe is required because HTTP/Axum types are not all UnwindSafe by default.
    let result = AssertUnwindSafe(next.run(req)).catch_unwind().await;

    result.unwrap_or_else(|err| {
        // Extraction du message de panic pour vos logs internes
        let message = if let Some(s) = err.downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = err.downcast_ref::<String>() {
            s.clone()
        } else {
            "Unknown critical error".to_string()
        };

        // Return a customised response (for example JSON).
        (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse { error: message })).into_response()
    })
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}
