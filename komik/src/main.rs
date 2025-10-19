use clap::Parser;
use confik::Config;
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

fn main() -> anyway::Result<()> {
    color_eyre::install()?;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(4 * 1024 * 1024)
        .build()?;

    runtime.block_on(boot())
}

async fn boot() -> anyway::Result<()> {
    let args = Args::parse();
    let config = Config::load(args.config).await?;
    let db_conn = db::connect(&config.database).await?;

    println!("{:?}", db_conn);

    let service = komik::init_service()?;
    komik::transport::serve(service, config).await?;

    Ok(())
}
