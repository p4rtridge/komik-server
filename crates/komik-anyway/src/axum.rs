use crate::Error;
use crate::ErrorType;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use komik_extractor::Json;
use serde::Serialize;
use std::fmt::Write;

macro_rules! dispatch_response {
    ($value:expr, $message:expr; {
        $($error_ty:pat => $status_code:expr),* $(,)?
    }) => {{
        match $value {
            $(
                $error_ty => to_axum_response($status_code, $message),
            )*
        }
    }};
}

#[derive(Serialize)]
struct ErrorResponse {
    code: u16,
    message: String,
}

impl ErrorResponse {
    #[inline]
    const fn new(code: u16, message: String) -> Self {
        Self { code, message }
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        tracing::debug!(error = ?self.error(), "An error occurred while processing request");

        if let Some(garde_report) = self.error().downcast_ref::<garde::Report>() {
            let messages = garde_report
                .iter()
                .fold(String::new(), |mut output, (path, error)| {
                    if !output.is_empty() {
                        output.push('\n');
                    }
                    let _ = write!(output, "{path}: {error}");

                    output
                });

            return to_axum_response(StatusCode::BAD_REQUEST, messages);
        }

        dispatch_response!(self.ty, self.to_string(); {
            ErrorType::BadRequest => StatusCode::BAD_REQUEST,
            ErrorType::Unauthorized => StatusCode::UNAUTHORIZED,
            ErrorType::Forbidden => StatusCode::FORBIDDEN,
            ErrorType::NotFound => StatusCode::NOT_FOUND,
            ErrorType::Conflict => StatusCode::CONFLICT,
            ErrorType::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
        })
    }
}

fn to_axum_response(status_code: StatusCode, message: String) -> Response {
    if StatusCode::INTERNAL_SERVER_ERROR == status_code {
        (
            status_code,
            Json(ErrorResponse::new(
                status_code.as_u16(),
                "Something went wrong".to_string(),
            )),
        )
            .into_response()
    } else {
        (
            status_code,
            Json(ErrorResponse::new(status_code.as_u16(), message)),
        )
            .into_response()
    }
}
