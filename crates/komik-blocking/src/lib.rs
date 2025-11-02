use eyre::{Result, WrapErr};
use rayon::ThreadPool;
use tokio::sync::oneshot;

#[inline]
async fn run_blocking<F, O>(pool: &ThreadPool, func: F) -> Result<O>
where
    F: FnOnce() -> O + Send + 'static,
    O: Send + 'static,
{
    let (sender, receiver) = oneshot::channel();
    let span = tracing::Span::current();

    pool.spawn(move || {
        let _parent = span.entered();
        let _rayon =
            tracing::info_span!("rayon-worker", id = %rayon::current_thread_index().unwrap())
                .entered();

        let out = func();

        if sender.send(out).is_err() {
            tracing::debug!("Failed to send back value from rayon threadpool");
        }
    });

    receiver
        .await
        .wrap_err("Failed to receive value from rayon threadpool")
}

macro_rules! define_rayon_pool {
    (name: $name:ident, span_name: $span_name:literal, description: $description:literal) => {
        #[tracing::instrument(name = $span_name, skip_all)]
        #[doc = $description]
        ///
        /// # Errors
        ///
        /// This function will return an `Err` if the provided closure (`func`) returns
        /// an error or if there is an issue communicating the result back while executing
        /// on the thread pool.
        ///
        /// # Panics
        ///
        /// This function will panic if it fails to build the global rayon
        /// thread pool. This initialization only happens once, on the first
        /// time this function is called.
        #[inline]
        pub async fn $name<F, O>(func: F) -> Result<O>
        where
            F: FnOnce() -> O + Send + 'static,
            O: Send + 'static,
        {
            use std::sync::LazyLock;

            static POOL: LazyLock<rayon::ThreadPool> = LazyLock::new(|| {
                rayon::ThreadPoolBuilder::new()
                    .thread_name(|idx| format!(concat!(stringify!($name, "_pool_{}")), idx))
                    .build()
                    .expect("Failed to build rayon threadpool")
            });

            $crate::run_blocking(&POOL, func).await
        }
    };
}

define_rayon_pool! {
    name: cpu,
    span_name: "cpu_pooler",
    description: "Spawn general-purpose CPU bound work (image conversion, compression, etc.)"
}

define_rayon_pool! {
    name: crypto,
    span_name: "crypto_pooler",
    description: "Spawn cryptography-related work (signature creation/verification, password hashing, etc)"
}

/// Spawn I/O-bound blocking work (blocking filesystem operations, blocking network operations, etc.)
///
/// # Errors
///
/// This function will return an `Err` if the provided closure (`func`)
/// returns an error.
#[inline]
pub async fn io<F, O>(func: F) -> Result<O>
where
    F: FnOnce() -> O + Send + 'static,
    O: Send + 'static,
{
    tokio::task::spawn_blocking(func)
        .await
        .wrap_err("Failed to run blocking I/O task")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[tokio::test]
    async fn test_cpu_pool() {
        let result = cpu(|| 2 + 2).await.unwrap();
        assert_eq!(result, 4);

        let main_thread_id = thread::current().id();
        let cpu_thread_id = cpu(|| thread::current().id()).await.unwrap();
        assert_ne!(
            main_thread_id, cpu_thread_id,
            "CPU task ran on the main tokio thread"
        );

        let is_rayon_thread = cpu(|| rayon::current_thread_index().is_some())
            .await
            .unwrap();
        assert!(is_rayon_thread, "CPU task did not run on a rayon thread");
    }

    #[tokio::test]
    async fn test_crypto_pool() {
        let result = crypto(|| {
            thread::sleep(Duration::from_millis(5));
            "hello_crypto".to_string()
        })
        .await;
        assert_eq!(result.unwrap(), "hello_crypto");

        let main_thread_id = thread::current().id();
        let crypto_thread_id = crypto(|| thread::current().id()).await.unwrap();
        assert_ne!(
            main_thread_id, crypto_thread_id,
            "Crypto task ran on the main tokio thread"
        );

        let is_rayon_thread = crypto(|| rayon::current_thread_index().is_some())
            .await
            .unwrap();
        assert!(is_rayon_thread, "Crypto task did not run on a rayon thread");
    }

    #[tokio::test]
    async fn test_io_pool() {
        let result = io(|| {
            thread::sleep(Duration::from_millis(5));
            "hello_io".to_string()
        })
        .await;
        assert_eq!(result.unwrap(), "hello_io");

        let main_thread_id = thread::current().id();
        let io_thread_id = io(|| thread::current().id()).await.unwrap();
        assert_ne!(
            main_thread_id, io_thread_id,
            "IO task ran on the main tokio thread"
        );
    }

    #[tokio::test]
    async fn test_concurrent_tasks() {
        let fut1 = cpu(|| {
            thread::sleep(Duration::from_millis(20));
            1
        });
        let fut2 = crypto(|| {
            thread::sleep(Duration::from_millis(20));
            2
        });
        let fut3 = io(|| {
            thread::sleep(Duration::from_millis(20));
            3
        });

        let (res1, res2, res3) = tokio::try_join!(fut1, fut2, fut3).unwrap();

        assert_eq!(res1, 1);
        assert_eq!(res2, 2);
        assert_eq!(res3, 3);
    }
}
