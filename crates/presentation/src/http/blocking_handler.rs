use std::future::Future;
use std::pin::Pin;

use axum::body::Body;
use axum::extract::Request;
use axum::handler::Handler;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use tokio::runtime::Handle;

/// Adapts an Axum handler to run on Tokio's blocking-thread pool.
///
/// This function allows handlers to be declared while moving their execution
/// away from the runtime's asynchronous threads.
///
/// # Arguments
///
/// * `handler` - Axum handler to execute in a `spawn_blocking` task.
///
/// # Returns
///
/// An adapter compatible with [`axum::handler::Handler`], usable directly
/// in a route declaration.
///
/// # Errors and panics
///
/// If the blocking task is cancelled, the failure is logged and a
/// `500 Internal Server Error` response is returned. Handler panics are propagated
/// so that Axum middleware, such as panic-catching middleware, can handle them.
pub(crate) fn blocking_handler<H, T, S>(handler: H) -> BlockingHandler<H>
where
    H: Handler<T, S>,
{
    BlockingHandler { handler }
}

/// Adapter that executes an Axum handler in Tokio's blocking-task pool.
///
/// The handler is called from a task created with [`tokio::task::spawn_blocking`].
/// Its future is driven by the current Tokio runtime so an asynchronous worker
/// thread is not blocked during handler execution.
pub(crate) struct BlockingHandler<H> {
    handler: H,
}

impl<H: Clone> Clone for BlockingHandler<H> {
    fn clone(&self) -> Self {
        Self { handler: self.handler.clone() }
    }
}

impl<H, T, S> Handler<T, S> for BlockingHandler<H>
where
    H: Handler<T, S>,
    S: Send + 'static,
{
    type Future = Pin<Box<dyn Future<Output = Response> + Send>>;

    fn call(self, request: Request<Body>, state: S) -> Self::Future {
        Box::pin(async move {
            let runtime = Handle::current();
            match tokio::task::spawn_blocking(move || runtime.block_on(self.handler.call(request, state))).await {
                Ok(response) => response,
                Err(error) if error.is_panic() => std::panic::resume_unwind(error.into_panic()),
                Err(error) => {
                    tracing::error!("Blocking HTTP handler task failed: {error}");
                    StatusCode::INTERNAL_SERVER_ERROR.into_response()
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::panic::AssertUnwindSafe;

    use axum::handler::Handler;
    use futures_util::FutureExt;

    use super::blocking_handler;

    async fn panicking_handler() {
        panic!("handler panic");
    }

    #[test]
    fn propagates_handler_panics_to_outer_middleware() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();

        let handler = blocking_handler::<_, ((),), ()>(panicking_handler);
        let result = runtime.block_on(
            AssertUnwindSafe(handler.call(axum::extract::Request::new(axum::body::Body::empty()), ())).catch_unwind(),
        );

        assert!(result.is_err());
    }
}
