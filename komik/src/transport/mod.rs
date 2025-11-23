use crate::state;
use axum::serve::ListenerExt;
use axum_extra::extract::cookie::{Cookie, SameSite};
use axum_extra::extract::SignedCookieJar;
use komik_anyway::Result;
use time::Duration;
use tokio::net::TcpListener;

mod handler;
mod middleware;
mod responder;
mod router;
mod signal;

/// Sets a cookie in the provided `SignedCookieJar` with specified attributes.
pub fn set_cookie<C>(cookies: SignedCookieJar, key_val: C, max_age: Duration) -> SignedCookieJar
where
    C: Into<Cookie<'static>>,
{
    let cookie = Cookie::build(key_val)
        .same_site(SameSite::Strict)
        .http_only(true)
        // TODO: make domain configurable
        .domain("localhost")
        .path("/")
        .max_age(max_age)
        .build();

    cookies.add(cookie)
}

/// Starts the Axum web server and listens for incoming connections.
///
/// This function sets up the application's router, binds the server to a
/// TCP socket, and runs the server until a shutdown
/// signal is received (e.g., Ctrl+C). It handles graceful shutdown
/// to allow in-flight requests to complete.
///
/// # Arguments
///
/// `service` - An instance of `state::Service` containing the application's
///   shared state, which will be accessible to all request handlers.
///
/// # Errors
///
/// This function will return an error if:
/// - Binding to the address fails (e.g., if the port is already in use).
/// - The Axum server itself encounters an unrecoverable error while running.
pub async fn serve(service: state::Service, config: komik_config::Config) -> Result<()> {
    let router = router::create(service);
    let listener = TcpListener::bind(("0.0.0.0", config.server.port))
        .await?
        .tap_io(|stream| {
            if let Err(error) = stream.set_nodelay(true) {
                tracing::trace!(?error, "Failed to set TCP_NODELAY for connection");
            }
        });

    tracing::info!("Serving on port {}", config.server.port);
    drop(config);

    axum::serve(listener, router)
        .with_graceful_shutdown(signal::shutdown_signal())
        .await?;

    Ok(())
}
