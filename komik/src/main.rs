use tikv_jemallocator::Jemalloc;
use komik::transport;

#[global_allocator]
static GLOBAL: Jemalloc = Jemalloc;

#[tokio::main]
async fn main() -> anyway::Result<()> {
    color_eyre::install()?;

    transport::serve().await?;

    Ok(())
}
