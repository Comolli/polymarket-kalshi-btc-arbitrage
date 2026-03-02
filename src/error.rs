use thiserror::Error;

#[derive(Error, Debug)]
pub enum ArbitrageError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON parsing failed: {0}")]
    Json(#[from] serde_json::Error),

    #[error("DateTime parsing failed: {0}")]
    DateTime(#[from] chrono::ParseError),

    #[error("Regex parsing failed: {0}")]
    Regex(#[from] regex::Error),

    #[error("Polymarket API error: {0}")]
    Polymarket(String),

    #[error("Kalshi API error: {0}")]
    Kalshi(String),

    #[error("Binance API error: {0}")]
    Binance(String),

    #[error("Market data error: {0}")]
    MarketData(String),

    #[error("Arbitrage calculation error: {0}")]
    Calculation(String),
}