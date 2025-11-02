use clap::Parser;
use komik_anyway::Result;
use komik_config::Config;
use komik_job::{task::TaskClient, job::mailer::confirmation::SendConfirmationMail};
use std::path::PathBuf;
use tikv_jemallocator::Jemalloc;

#[global_allocator]
static GLOBAL: Jemalloc = Jemalloc;

/// Komik server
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

    let db_conn = komik_db::connect(&config.database).await?;
    let task_client = TaskClient::new(&config.database).await?;
    
    task_client.push(SendConfirmationMail).await?;

    let service = komik::init_service(db_conn)?;
    komik::transport::serve(service, config).await?;

    Ok(())
}
