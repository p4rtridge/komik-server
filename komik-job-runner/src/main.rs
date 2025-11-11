use clap::Parser;
use komik_anyway::Result;
use komik_config::Config;
use komik_email::Mailing;
use komik_job::worker::TaskWorker;
use std::path::PathBuf;
use tikv_jemallocator::Jemalloc;

#[global_allocator]
static GLOBAL: Jemalloc = Jemalloc;

#[derive(Parser)]
#[command(version)]
struct Args {
    /// Path to the configuration file
    #[clap(short, long, default_value = "config.toml")]
    config: PathBuf,
}

fn main() -> Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(4 * 1024 * 1024)
        .build()?;

    runtime.block_on(boot())
}

async fn boot() -> Result<()> {
    let args = Args::parse();
    let config = Config::load(args.config).await?;
    let _guard = komik_observability::init(&config)?;

    let mailing = Mailing::new(&config.email)?;

    let service = komik_job_runner::init_service(mailing)?;

    TaskWorker::builder()
        .name(komik_job_runner::worker_name())
        .db_cfg(&config.database)
        .ctx(service)
        .build()
        .start(komik_job_runner::handler)
        .await
}
