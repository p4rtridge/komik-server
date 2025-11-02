use axum::{
    http::{header, HeaderMap, HeaderValue, Request, StatusCode},
    {
        body::Body,
        extract::FromRequest,
        response::{IntoResponse, Response},
    },
};
use bytes::{BufMut, Bytes, BytesMut};
use serde::{de::DeserializeOwned, Serialize};
use sonic_rs::Error;
use std::ops::{Deref, DerefMut};

#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct Json<T>(pub T);

impl<T, S> FromRequest<S> for Json<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request(req: Request<Body>, state: &S) -> Result<Self, Self::Rejection> {
        if json_content_type(req.headers()) {
            let bytes = Bytes::from_request(req, state)
                .await
                .map_err(IntoResponse::into_response)?;

            let value = match sonic_rs::from_slice(&bytes) {
                Ok(value) => value,
                Err(error) => {
                    tracing::debug!(?error, "Failed to parse JSON payload");
                    return Err(StatusCode::BAD_REQUEST.into_response());
                }
            };

            Ok(Self(value))
        } else {
            Err(StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response())
        }
    }
}

impl<T> IntoResponse for Json<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        match into_bytes(&self.0) {
            Ok(bytes) => (
                [(
                    header::CONTENT_TYPE,
                    HeaderValue::from_static(mime::APPLICATION_JSON.as_ref()),
                )],
                bytes,
            )
                .into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                [(
                    header::CONTENT_TYPE,
                    HeaderValue::from_static(mime::TEXT_PLAIN_UTF_8.as_ref()),
                )],
                err.to_string(),
            )
                .into_response(),
        }
    }
}

impl<T> Deref for Json<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for Json<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T> From<T> for Json<T> {
    fn from(inner: T) -> Self {
        Self(inner)
    }
}

fn json_content_type(headers: &HeaderMap) -> bool {
    let Some(content_type) = headers.get(header::CONTENT_TYPE) else {
        return false;
    };

    let Ok(content_type) = content_type.to_str() else {
        return false;
    };

    let Ok(mime) = content_type.parse::<mime::Mime>() else {
        return false;
    };

    mime.type_() == "application"
        && (mime.subtype() == "json" || mime.suffix().is_some_and(|name| name == "json"))
}

fn into_bytes<T: Serialize>(value: &T) -> Result<Bytes, Error> {
    // Use a small initial capacity of 128 bytes like serde_json::to_vec
    // https://docs.rs/serde_json/1.0.82/src/serde_json/ser.rs.html#2189
    let mut buf = BytesMut::with_capacity(128).writer();
    sonic_rs::to_writer(&mut buf, value)?;
    Ok(buf.into_inner().freeze())
}

#[cfg(test)]
mod tests {
    use crate::Json;
    use axum::body::Body;
    use axum::extract::FromRequest;
    use axum::http::{header, HeaderMap, HeaderValue, Request, Response, StatusCode};
    use axum::response::IntoResponse;
    use bytes::Bytes;
    use serde::{Serialize, Serializer};
    use sonic_rs::{json, Value};

    fn mk_req(ct: Option<&str>, body: &'static str) -> Request<Body> {
        let mut builder = Request::builder();
        if let Some(ct) = ct {
            builder = builder.header(header::CONTENT_TYPE, ct);
        }
        builder.body(Body::from(body)).unwrap()
    }

    #[test]
    fn json_content_type() {
        struct TestCase {
            name: &'static str,
            content_type: Option<&'static str>,
            expected: bool,
        }

        let test_cases = [
            TestCase {
                name: "application/json",
                content_type: Some("application/json"),
                expected: true,
            },
            TestCase {
                name: "application/json with charset",
                content_type: Some("application/json; charset=utf-8"),
                expected: true,
            },
            TestCase {
                name: "application/hal+json",
                content_type: Some("application/hal+json"),
                expected: true,
            },
            TestCase {
                name: "application/problem+json with charset",
                content_type: Some("application/problem+json; charset=utf-8"),
                expected: true,
            },
            TestCase {
                name: "text/plain (invalid)",
                content_type: Some("text/plain"),
                expected: false,
            },
            TestCase {
                name: "missing header",
                content_type: None,
                expected: false,
            },
            TestCase {
                name: "not application/*",
                content_type: Some("text/json"),
                expected: false,
            },
            TestCase {
                name: "application/json-seq (invalid subtype)",
                content_type: Some("application/json-seq"),
                expected: false,
            },
        ];

        for case in test_cases {
            let mut headers = HeaderMap::new();
            if let Some(value) = case.content_type {
                headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(value));
            }

            let result = super::json_content_type(&headers);
            assert_eq!(
                result, case.expected,
                "failed case: {} (content-type = {:?})",
                case.name, case.content_type
            );
        }
    }

    #[test]
    fn into_bytes() {
        enum Payload<'a> {
            Value(Value),
            Str(&'a str),
        }

        impl Serialize for Payload<'_> {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                match self {
                    Payload::Value(v) => v.serialize(serializer),
                    Payload::Str(s) => s.serialize(serializer),
                }
            }
        }

        struct TestCase<'a> {
            name: &'static str,
            payload: Payload<'a>,
            expected_body: Value,
        }

        let cases = [
            TestCase {
                name: "simple struct",
                payload: Payload::Value(json!({"x": 1, "y": 2})),
                expected_body: json!({"x": 1, "y": 2}),
            },
            TestCase {
                name: "struct with string",
                payload: Payload::Value(json!({"id": 101, "username": "alice"})),
                expected_body: json!({"id": 101, "username": "alice"}),
            },
            TestCase {
                name: "simple number",
                payload: Payload::Value(json!(123)),
                expected_body: json!(123),
            },
            TestCase {
                name: "simple string",
                payload: Payload::Str("hello world"),
                expected_body: json!("hello world"),
            },
            TestCase {
                name: "empty object",
                payload: Payload::Value(json!({})),
                expected_body: json!({}),
            },
        ];

        for case in &cases {
            let result = super::into_bytes(&case.payload);

            assert!(
                result.is_ok(),
                "case: {}: expected success, got err: {:?}",
                case.name,
                result.err()
            );

            let result_value: Value = sonic_rs::from_slice(&result.unwrap()).expect(&format!(
                "case: {}: failed to parse result bytes",
                case.name
            ));

            assert_eq!(result_value, case.expected_body, "case: {}", case.name);
        }
    }

    #[tokio::test]
    async fn from_request() {
        struct Case {
            name: &'static str,
            content_type: Option<&'static str>,
            body: &'static str,
            expect: Result<Value, StatusCode>,
        }

        let cases = [
            Case {
                name: "success valid json with application/json",
                content_type: Some("application/json"),
                body: r#"{ "a": 42, "b": "hi" }"#,
                expect: Ok(json!({ "a": 42, "b": "hi" })),
            },
            Case {
                name: "bad json -> 400",
                content_type: Some("application/json"),
                body: "{ not valid json }",
                expect: Err(StatusCode::BAD_REQUEST),
            },
            Case {
                name: "missing content-type -> 415",
                content_type: None,
                body: r#"{ "a": 1 }"#,
                expect: Err(StatusCode::UNSUPPORTED_MEDIA_TYPE),
            },
            Case {
                name: "wrong content-type -> 415",
                content_type: Some("text/plain"),
                body: r#"{ "a": 1 }"#,
                expect: Err(StatusCode::UNSUPPORTED_MEDIA_TYPE),
            },
        ];

        for case in cases {
            let req = mk_req(case.content_type, case.body);

            match case.expect {
                Ok(expected_value) => {
                    let got = Json::<Value>::from_request(req, &()).await.unwrap();
                    assert_eq!(
                        got.0, expected_value,
                        "parsed value mismatch for case `{}`",
                        case.name
                    );
                }
                Err(expected_status) => {
                    let err = Json::<Value>::from_request(req, &()).await.unwrap_err();
                    assert_eq!(
                        err.status(),
                        expected_status,
                        "unexpected status for case `{}`",
                        case.name
                    );
                }
            }
        }
    }

    #[tokio::test]
    async fn into_response() {
        #[derive(Serialize)]
        struct Out {
            x: i32,
            y: &'static str,
        }

        struct Failing;
        impl Serialize for Failing {
            fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                Err(serde::ser::Error::custom("boom"))
            }
        }

        enum Payload {
            Out(Out),
            Failing(Failing),
        }

        struct Case {
            name: &'static str,
            payload: Payload,
            expected_status: StatusCode,
            expected_content_type: &'static str,
            expected_body_json: Option<Value>,
            expected_body_contains: Option<&'static str>,
        }

        let cases = [
            Case {
                name: "success",
                payload: Payload::Out(Out { x: 1, y: "ok" }),
                expected_status: StatusCode::OK,
                expected_content_type: mime::APPLICATION_JSON.as_ref(),
                expected_body_json: Some(json!({"x":1,"y":"ok"})),
                expected_body_contains: None,
            },
            Case {
                name: "serialize error -> 500",
                payload: Payload::Failing(Failing),
                expected_status: StatusCode::INTERNAL_SERVER_ERROR,
                expected_content_type: mime::TEXT_PLAIN_UTF_8.as_ref(),
                expected_body_json: None,
                expected_body_contains: Some("boom"),
            },
        ];

        for case in &cases {
            let resp: Response<Body> = match &case.payload {
                Payload::Out(o) => axum::Json(o).into_response(),
                Payload::Failing(f) => axum::Json(f).into_response(),
            };

            assert_eq!(resp.status(), case.expected_status, "case {}", case.name);

            let ct = resp.headers().get(header::CONTENT_TYPE).unwrap();
            assert_eq!(
                ct, case.expected_content_type,
                "case {} content-type",
                case.name
            );

            let body_bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
                .await
                .unwrap();

            if let Some(expected_json) = &case.expected_body_json {
                let got: Value = sonic_rs::from_slice(&body_bytes).unwrap();
                assert_eq!(&got, expected_json, "case {} body json", case.name);
            }

            if let Some(substr) = case.expected_body_contains {
                let s = String::from_utf8(body_bytes.to_vec()).unwrap();
                assert!(
                    s.to_lowercase().contains(substr),
                    "case {} body contains",
                    case.name
                );
            }
        }
    }
}
