pub mod types;
pub mod stream;
pub mod consumer;
pub mod config;
pub mod picture;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter("info").init();

    picture::main_windows().await?;
    
    let urls = config::load_rtsp_urls();
    let receivers = stream::init(urls).await?;

    consumer::render_consumer_loop(receivers).await;

    Ok(())
}
