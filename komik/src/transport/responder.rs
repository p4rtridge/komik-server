use axum::response::{IntoResponse, Response};
use komik_extractor::Json;
use serde::Serialize;

pub struct ResponseJson<T = ()> {
    pub data: T,
}

impl ResponseJson<()> {
    #[must_use]
    pub const fn new() -> Self {
        Self { data: () }
    }
}

impl<T> From<T> for ResponseJson<T>
where
    T: Serialize,
{
    fn from(data: T) -> Self {
        Self { data }
    }
}

impl<T> IntoResponse for ResponseJson<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        let expanded = sonic_rs::json!({
            "status": "success",
            "data": self.data,
        });

        Json(expanded).into_response()
    }
}
