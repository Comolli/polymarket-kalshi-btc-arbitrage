use crate::error::ArbitrageError;
use crate::models::*;
use crate::clients::binance::BinanceClient;
use crate::clients::market_urls::get_current_market_urls;
use regex::Regex;
use reqwest::Client;

const KALSHI_API_URL: &str = "https://api.elections.kalshi.com/trade-api/v2/markets";

pub struct KalshiClient {
    client: Client,
    binance_client: BinanceClient,
    strike_regex: Regex,
}

impl KalshiClient {
    pub fn new() -> Result<Self, ArbitrageError> {
        Ok(Self {
            client: Client::new(),
            binance_client: BinanceClient::new(),
            strike_regex: Regex::new(r"\$([\d,]+)")?,
        })
    }

    pub async fn fetch_kalshi_data_struct(&self) -> Result<KalshiData, ArbitrageError> {
        // Get current market info
        let market_info = get_current_market_urls()?;

        // Extract event ticker from URL
        let event_ticker = market_info.kalshi
            .split('/')
            .last()
            .ok_or_else(|| ArbitrageError::MarketData("Invalid Kalshi URL".to_string()))?
            .to_uppercase();

        // Fetch Current BTC Price
        let current_price = self.binance_client.get_current_price().await.ok();

        // Fetch Kalshi Markets
        let markets = self.get_kalshi_markets(&event_ticker).await?;

        Ok(KalshiData {
            event_ticker,
            current_price,
            markets,
        })
    }

    async fn get_kalshi_markets(&self, event_ticker: &str) -> Result<Vec<KalshiMarket>, ArbitrageError> {
        let response = self
            .client
            .get(KALSHI_API_URL)
            .query(&[
                ("limit", "100"),
                ("event_ticker", event_ticker),
            ])
            .send()
            .await?;

        let data: KalshiMarketsResponse = response.json().await?;

        let mut market_data = Vec::new();

        for market in data.markets {
            let strike = self.parse_strike(&market.subtitle)?;
            if strike > 0.0 {
                market_data.push(KalshiMarket {
                    strike,
                    yes_bid: market.yes_bid,
                    yes_ask: market.yes_ask,
                    no_bid: market.no_bid,
                    no_ask: market.no_ask,
                    subtitle: market.subtitle,
                });
            }
        }

        // Sort by strike price
        market_data.sort_by(|a, b| a.strike.partial_cmp(&b.strike).unwrap());

        Ok(market_data)
    }

    fn parse_strike(&self, subtitle: &str) -> Result<f64, ArbitrageError> {
        if let Some(captures) = self.strike_regex.captures(subtitle) {
            if let Some(strike_str) = captures.get(1) {
                let clean_strike = strike_str.as_str().replace(',', "");
                return clean_strike.parse::<f64>()
                    .map_err(|_| ArbitrageError::Kalshi("Failed to parse strike price".to_string()));
            }
        }
        Ok(0.0)
    }
}