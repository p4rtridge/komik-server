use crate::service;
use std::ops::Deref;
use triomphe::Arc;

macro_rules! impl_from_ref {
    ($source:path; [ $($target:path => $extract_impl:expr),+ ]) => {
        $(
            impl ::axum::extract::FromRef<$source> for $target {
                fn from_ref(input: &$source) -> Self {
                    #[allow(clippy::redundant_closure_call)]
                    ($extract_impl)(input)
                }
            }
        )+
    };
}

pub struct ServiceInner {
    pub greet: service::greet::GreetService,
}

#[derive(Clone)]
pub struct Service(Arc<ServiceInner>);

impl_from_ref!(Service; [
    service::greet::GreetService => |input: &Service| input.greet.clone()
]);

impl Deref for Service {
    type Target = ServiceInner;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<ServiceInner> for Service {
    fn from(inner: ServiceInner) -> Self {
        Self(Arc::new(inner))
    }
}
