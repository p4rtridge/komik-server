use tokio::signal;

pub async fn shutdown_signal() {
    let ctrl_c = signal::ctrl_c();

    #[cfg(unix)]
    let unix_signal = async {
        let mut terminate = signal::unix::signal(signal::unix::SignalKind::terminate()).unwrap();
        let mut quit = signal::unix::signal(signal::unix::SignalKind::quit()).unwrap();

        tokio::select! {
            _ = terminate.recv() => (),
            _ = quit.recv() => (),
        }
    };

    tokio::select! {
        _ = ctrl_c => {},
        () = unix_signal => {}
    }

    tracing::info!("signal received, shutting down");
}
