use tikv_jemallocator::Jemalloc;
use komik::{init_service, transport};

#[global_allocator]
static GLOBAL: Jemalloc = Jemalloc;

#[tokio::main]
async fn main() -> anyway::Result<()> {
    color_eyre::install()?;
    
    let service = init_service()?;

    transport::serve(service).await?;

    Ok(())
}
