use axum::serve::ListenerExt;
use tokio::net::TcpListener;

mod router;
mod signal;

pub async fn serve() -> anyway::Result<()> {
    let router = router::create();
    let listener = TcpListener::bind("127.0.0.1:8080").await?.tap_io(|stream| {
        if let Err(error) = stream.set_nodelay(true) {
            tracing::trace!(?error, "failed to set TCP_NODELAY for connection");
        }
    });

    axum::serve(listener, router)
        .with_graceful_shutdown(signal::shutdown_signal())
        .await?;

    Ok(())
}
