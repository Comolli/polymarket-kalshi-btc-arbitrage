use crate::error::ArbitrageError;
use crate::models::{BinancePriceResponse, BinanceKlineResponse};
use chrono::{DateTime, Utc};
use reqwest::Client;

const BINANCE_PRICE_URL: &str = "https://api.binance.com/api/v3/ticker/price";
const BINANCE_KLINES_URL: &str = "https://api.binance.com/api/v3/klines";
const SYMBOL: &str = "BTCUSDT";

pub struct BinanceClient {
    client: Client,
}

impl BinanceClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub async fn get_current_price(&self) -> Result<f64, ArbitrageError> {
        let response = self
            .client
            .get(BINANCE_PRICE_URL)
            .query(&[("symbol", SYMBOL)])
            .send()
            .await?;

        let data: BinancePriceResponse = response.json().await?;
        let price = data.price.parse::<f64>()
            .map_err(|_| ArbitrageError::Binance("Failed to parse price".to_string()))?;

        Ok(price)
    }

    pub async fn get_open_price(&self, target_time_utc: DateTime<Utc>) -> Result<f64, ArbitrageError> {
        let timestamp_ms = target_time_utc.timestamp_millis();

        let params = [
            ("symbol", SYMBOL),
            ("interval", "1h"),
            ("startTime", &timestamp_ms.to_string()),
            ("limit", "1"),
        ];

        let response = self
            .client
            .get(BINANCE_KLINES_URL)
            .query(&params)
            .send()
            .await?;

        let klines: Vec<BinanceKlineResponse> = response.json().await?;

        if klines.is_empty() {
            return Err(ArbitrageError::Binance("No kline data available".to_string()));
        }

        let open_price = klines[0].open_price.parse::<f64>()
            .map_err(|_| ArbitrageError::Binance("Failed to parse open price".to_string()))?;

        Ok(open_price)
    }
}