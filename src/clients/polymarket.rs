use crate::error::ArbitrageError;
use crate::models::*;
use crate::clients::binance::BinanceClient;
use crate::clients::market_urls::get_current_market_urls;
use reqwest::Client;
use std::collections::HashMap;

const POLYMARKET_API_URL: &str = "https://gamma-api.polymarket.com/events";
const CLOB_API_URL: &str = "https://clob.polymarket.com/book";

pub struct PolymarketClient {
    client: Client,
    binance_client: BinanceClient,
}

impl PolymarketClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            binance_client: BinanceClient::new(),
        }
    }

    pub async fn fetch_polymarket_data_struct(&self) -> Result<PolymarketData, ArbitrageError> {
        // Get current market info
        let market_info = get_current_market_urls()?;

        // Extract slug from URL
        let slug = market_info.polymarket
            .split('/')
            .last()
            .ok_or_else(|| ArbitrageError::MarketData("Invalid Polymarket URL".to_string()))?
            .to_string();

        // Fetch Data
        let prices = self.get_polymarket_data(&slug).await?;
        let current_price = self.binance_client.get_current_price().await.ok();
        let price_to_beat = self.binance_client.get_open_price(market_info.target_time_utc).await.ok();

        Ok(PolymarketData {
            price_to_beat,
            current_price,
            prices,
            slug,
            target_time_utc: market_info.target_time_utc,
        })
    }

    async fn get_polymarket_data(&self, slug: &str) -> Result<HashMap<String, f64>, ArbitrageError> {
        // 1. Get Event Details to find Token IDs
        let response = self
            .client
            .get(POLYMARKET_API_URL)
            .query(&[("slug", slug)])
            .send()
            .await?;

        let events: Vec<serde_json::Value> = response.json().await?;

        if events.is_empty() {
            return Err(ArbitrageError::Polymarket("Event not found".to_string()));
        }

        let event = &events[0];
        let markets = event["markets"]
            .as_array()
            .ok_or_else(|| ArbitrageError::Polymarket("Markets not found in event".to_string()))?;

        if markets.is_empty() {
            return Err(ArbitrageError::Polymarket("No markets in event".to_string()));
        }

        let market = &markets[0];

        // Get Token IDs - these are stored as JSON strings in the API response
        let clob_token_ids_str = market["clobTokenIds"]
            .as_str()
            .ok_or_else(|| ArbitrageError::Polymarket("clobTokenIds not found".to_string()))?;

        let outcomes_str = market["outcomes"]
            .as_str()
            .ok_or_else(|| ArbitrageError::Polymarket("outcomes not found".to_string()))?;

        // Parse the JSON strings
        let clob_token_ids: Vec<String> = serde_json::from_str(clob_token_ids_str)
            .map_err(|_| ArbitrageError::Polymarket("Failed to parse clobTokenIds".to_string()))?;

        let outcomes: Vec<String> = serde_json::from_str(outcomes_str)
            .map_err(|_| ArbitrageError::Polymarket("Failed to parse outcomes".to_string()))?;

        if clob_token_ids.len() != 2 {
            return Err(ArbitrageError::Polymarket("Unexpected number of tokens".to_string()));
        }

        // 2. Fetch Price for each Token from CLOB
        let mut prices = HashMap::new();

        for (outcome, token_id) in outcomes.iter().zip(clob_token_ids.iter()) {
            let price = self.get_clob_price(token_id).await?;
            prices.insert(outcome.clone(), price);
        }

        Ok(prices)
    }

    async fn get_clob_price(&self, token_id: &str) -> Result<f64, ArbitrageError> {
        let response = self
            .client
            .get(CLOB_API_URL)
            .query(&[("token_id", token_id)])
            .send()
            .await?;

        let data: ClobBookResponse = response.json().await?;

        let best_ask = if !data.asks.is_empty() {
            // Find the minimum ask price
            data.asks
                .iter()
                .map(|ask| ask.price.parse::<f64>())
                .collect::<Result<Vec<f64>, _>>()
                .map_err(|_| ArbitrageError::Polymarket("Failed to parse ask price".to_string()))?
                .into_iter()
                .fold(f64::INFINITY, f64::min)
        } else {
            0.0
        };

        Ok(best_ask)
    }
}