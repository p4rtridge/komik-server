use axum::extract::Request;
use axum::http::{HeaderMap, HeaderName};
use axum::response::Response;
use std::pin::Pin;
use std::task::{Context, Poll};
use tower::{Layer, Service};

#[derive(Clone)]
pub struct PropagateHeaderLayer {
    // TODO: use HashSet for better performance
    allowed_headers: Vec<HeaderName>,
}

impl PropagateHeaderLayer {
    #[must_use]
    pub fn new<T>(allow_headers: T) -> Self
    where
        T: Into<Vec<HeaderName>>,
    {
        Self {
            allowed_headers: allow_headers.into(),
        }
    }
}

impl<S> Layer<S> for PropagateHeaderLayer {
    type Service = PropagateHeaderMiddleware<S>;

    fn layer(&self, inner: S) -> Self::Service {
        PropagateHeaderMiddleware {
            inner,
            allow_headers: self.allowed_headers.clone(),
        }
    }
}

#[derive(Clone)]
pub struct PropagateHeaderMiddleware<S> {
    inner: S,
    allow_headers: Vec<HeaderName>,
}

impl<S> Service<Request> for PropagateHeaderMiddleware<S>
where
    S: Service<Request, Response = Response> + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future =
        Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send + 'static>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request) -> Self::Future {
        let req_headers = req.headers();
        let mut propagate_headers = HeaderMap::new();

        for (header_name, header_value) in req_headers {
            if self.allow_headers.contains(header_name) {
                propagate_headers.insert(header_name, header_value.clone());
            }
        }

        let future = self.inner.call(req);

        Box::pin(async move {
            let mut response = future.await?;

            for (header_name, header_value) in &propagate_headers {
                if !response.headers().contains_key(header_name) {
                    println!(
                        "Propagating header: {:?}, {:?}",
                        header_name,
                        response.headers()
                    );
                    response
                        .headers_mut()
                        .insert(header_name, header_value.clone());
                }
            }

            Ok(response)
        })
    }
}
