use komik_anyway::Result;
use komik_db::PgPool;
use komik_job::client::TaskClient;
use komik_service::job::Job;
use state::{Service, ServiceInner};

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
pub fn init_service(db_conn: PgPool, task_client: TaskClient<Job>) -> Result<Service> {
    let auth_service = komik_service::auth::AuthService::builder()
        .db_pool(db_conn)
        .task_scheduler(task_client)
        .build();

    Ok(ServiceInner {
         auth_service
    }
    .into())
}
