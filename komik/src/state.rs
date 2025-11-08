use komik_service::auth::AuthService;

#[komik_derive::komik_state]
pub struct Service {
    pub auth_service: AuthService,
}
