use tikv_jemallocator::Jemalloc;

#[global_allocator]
static GLOBAL: Jemalloc = Jemalloc;

#[tokio::main]
async fn main() -> anyway::Result<()> {
    color_eyre::install()?;

    Ok(())
}
