use crate::consts::{CACHE_CONTROL_AGE_SECS, CACHE_CONTROL_REVALIDATE_SECS};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use komik_extractor::Json;
use serde::Serialize;

#[allow(dead_code)]
pub type PublicCacheResponseJson<T = ()> = ApiWrapper<true, true, T>;
pub type PrivateCacheResponseJson<T = ()> = ApiWrapper<true, false, T>;
pub type NoCacheResponseJson<T = ()> = ApiWrapper<false, false, T>;

#[derive(Serialize)]
pub struct ApiWrapper<const CACHE: bool, const PUBLIC_CACHE: bool, T> {
    status: &'static str,
    data: T,
}

impl<const CACHE: bool, const PUBLIC_CACHE: bool> ApiWrapper<CACHE, PUBLIC_CACHE, ()> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            status: "success",
            data: (),
        }
    }
}

impl<const CACHE: bool, const PUBLIC_CACHE: bool, T> From<T> for ApiWrapper<CACHE, PUBLIC_CACHE, T>
where
    T: Serialize,
{
    fn from(data: T) -> Self {
        Self {
            status: "success",
            data,
        }
    }
}

impl<const CACHE: bool, const PUBLIC_CACHE: bool, T> IntoResponse
    for ApiWrapper<CACHE, PUBLIC_CACHE, T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        let expanded = Json(self);

        let cache_control_value = if PUBLIC_CACHE {
            format!(
                "public, s-maxage={CACHE_CONTROL_AGE_SECS}, stale-while-revalidate={CACHE_CONTROL_REVALIDATE_SECS}"
            )
        } else {
            format!(
                "private, max-age={CACHE_CONTROL_AGE_SECS}, stale-while-revalidate={CACHE_CONTROL_REVALIDATE_SECS}"
            )
        };

        if CACHE {
            ([(header::CACHE_CONTROL, cache_control_value)], expanded).into_response()
        } else {
            expanded.into_response()
        }
    }
}
