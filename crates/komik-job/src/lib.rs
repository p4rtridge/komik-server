use apalis::prelude::{Data, Worker};
use komik_anyway::Error;

pub use apalis::prelude::TaskId;

pub mod job;
pub mod task;

pub trait Runnable {
    type Context: Send + Sync + 'static;
    type Error: Into<Error> + Send;

    fn handle(&self, ctx: Self::Context) -> impl Future<Output = Result<(), Self::Error>> + Send;
}

#[komik_derive::komik_service]
pub struct Context {}

pub type RunnerContext = Data<Context>;
pub type WorkerContext = Worker<apalis::prelude::Context>;
