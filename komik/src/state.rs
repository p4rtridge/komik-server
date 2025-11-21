use axum::extract::FromRef;
use axum_extra::extract::cookie;
use komik_service::auth::AuthService;
use komik_service::user::UserService;

#[derive(Clone)]
pub struct SessionConfig {
    pub cookie_key: cookie::Key,
}

impl SessionConfig {
    #[must_use]
    pub fn new(key: &str) -> Self {
        Self {
            cookie_key: cookie::Key::from(key.as_bytes()),
        }
    }
}

#[komik_derive::komik_state]
pub struct Service {
    pub auth_service: AuthService,
    pub session_config: SessionConfig,
    pub user_service: UserService,
}

impl FromRef<Service> for cookie::Key {
    fn from_ref(state: &Service) -> Self {
        state.session_config.cookie_key.clone()
    }
}