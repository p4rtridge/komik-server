use komik_anyway::Result;
use state::{Service, ServiceInner};

pub mod service;
pub mod state;
pub mod transport;

/// Initializes the application's core `Service` container.
///
/// This function constructs and configures all necessary sub-services,
/// and bundles them into a single `Service` instance.
/// This instance acts as a central point for accessing application functionalities.
///
/// # Errors
///
/// This function will return an error if any of the underlying services fail
/// during their initialization. For example, this could happen if a configuration
/// is invalid or a required resource is unavailable.
///
/// # Examples
///
/// ```
/// if let Err(e) = komik::init_service() {
///     eprintln!("Failed to initialize services: {:?}", e);
/// }
/// ```
pub fn init_service() -> Result<Service> {
    let greet_service = service::greet::GreetService::builder().build();

    Ok(ServiceInner {
        greet: greet_service,
    }
    .into())
}
