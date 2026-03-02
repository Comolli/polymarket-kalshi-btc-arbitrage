use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolymarketData {
    pub price_to_beat: Option<f64>,
    pub current_price: Option<f64>,
    pub prices: std::collections::HashMap<String, f64>, // "Up" and "Down" prices
    pub slug: String,
    pub target_time_utc: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KalshiMarket {
    pub strike: f64,
    pub yes_bid: i32, // in cents
    pub yes_ask: i32, // in cents
    pub no_bid: i32,  // in cents
    pub no_ask: i32,  // in cents
    pub subtitle: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KalshiData {
    pub event_ticker: String,
    pub current_price: Option<f64>,
    pub markets: Vec<KalshiMarket>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArbitrageCheck {
    pub kalshi_strike: f64,
    pub kalshi_yes: f64, // converted to dollars
    pub kalshi_no: f64,  // converted to dollars
    pub check_type: String,
    pub poly_leg: String,
    pub kalshi_leg: String,
    pub poly_cost: f64,
    pub kalshi_cost: f64,
    pub total_cost: f64,
    pub is_arbitrage: bool,
    pub margin: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArbitrageResponse {
    pub timestamp: DateTime<Utc>,
    pub polymarket: Option<PolymarketData>,
    pub kalshi: Option<KalshiData>,
    pub checks: Vec<ArbitrageCheck>,
    pub opportunities: Vec<ArbitrageCheck>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MarketUrls {
    pub polymarket: String,
    pub kalshi: String,
    pub target_time_utc: DateTime<Utc>,
    pub target_time_et: DateTime<chrono::FixedOffset>,
}

// Polymarket API response structures
#[derive(Debug, Deserialize)]
pub struct PolymarketEventResponse {
    pub data: Vec<PolymarketEvent>,
}

#[derive(Debug, Deserialize)]
pub struct PolymarketEvent {
    pub markets: Vec<PolymarketMarket>,
}

#[derive(Debug, Deserialize)]
pub struct PolymarketMarket {
    pub clob_token_ids: String, // JSON string that needs to be parsed
    pub outcomes: String,       // JSON string that needs to be parsed
}

#[derive(Debug, Deserialize)]
pub struct ClobBookResponse {
    pub bids: Vec<PriceSize>,
    pub asks: Vec<PriceSize>,
}

#[derive(Debug, Deserialize)]
pub struct PriceSize {
    pub price: String,
    pub size: String,
}

// Kalshi API response structures
#[derive(Debug, Deserialize)]
pub struct KalshiMarketsResponse {
    pub markets: Vec<KalshiMarketRaw>,
}

#[derive(Debug, Deserialize)]
pub struct KalshiMarketRaw {
    pub subtitle: String,
    pub yes_bid: i32,
    pub yes_ask: i32,
    pub no_bid: i32,
    pub no_ask: i32,
}

// Binance API response structures
#[derive(Debug, Deserialize)]
pub struct BinancePriceResponse {
    pub price: String,
}

#[derive(Debug, Deserialize)]
pub struct BinanceKlineResponse {
    #[serde(rename = "1")]
    pub open_price: String,
}