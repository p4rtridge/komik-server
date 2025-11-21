use komik_anyway::Result;
use komik_config::Config;
use komik_job::client::TaskClient;
use komik_service::job;
use state::{Service, ServiceInner};

pub mod consts;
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
pub async fn init_service(config: &Config) -> Result<Service> {
    let db_conn = komik_db::connect(&config.database).await?;
    let task_client = TaskClient::<job::Job>::new(&config.database).await?;

    let auth_service = komik_service::auth::AuthService::builder()
        .db_pool(db_conn.clone())
        .task_scheduler(task_client)
        .secret_key(&config.auth.secret)
        .issuer(config.auth.issuer.to_string())
        .confirmation_token_expiration_seconds(config.auth.confirmation_token_expiration_seconds)
        .access_token_expiration_seconds(config.auth.access_token_expiration_seconds)
        .refresh_token_expiration_seconds(config.auth.refresh_token_expiration_seconds)
        .build();
    
    let user_service = komik_service::user::UserService::builder()
        .db_pool(db_conn)
        .build();

    let session_config = state::SessionConfig::new(config.auth.session_key.as_str());

    Ok(ServiceInner {
        auth_service,
        session_config,
        user_service,
    }
    .into())
}
