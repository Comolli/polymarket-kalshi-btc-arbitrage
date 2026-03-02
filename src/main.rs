mod error;
mod models;
mod clients;
mod arbitrage;
mod api;

use std::time::Duration;
use tokio::time;
use tracing::{info, error};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    info!("Starting Polymarket-Kalshi Arbitrage Bot...");

    // Start the web server in a separate task
    let api_handle = tokio::spawn(async {
        let app = api::create_router();
        let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
        info!("Web server listening on http://0.0.0.0:8000");
        axum::serve(listener, app).await.unwrap();
    });

    // Main arbitrage loop
    let arbitrage_handle = tokio::spawn(async {
        loop {
            match arbitrage::check_arbitrage().await {
                Ok(_) => info!("Arbitrage check completed successfully"),
                Err(e) => error!("Arbitrage check failed: {}", e),
            }

            // Wait for 1 second before next check
            time::sleep(Duration::from_secs(1)).await;
        }
    });

    // Wait for both tasks
    tokio::try_join!(api_handle, arbitrage_handle)?;

    Ok(())
}