use axum::{
    routing::get,
    Router,
    Json,
    http::StatusCode,
    response::IntoResponse,
};
use tower_http::cors::CorsLayer;
use crate::models::*;
use crate::clients::{polymarket::PolymarketClient, kalshi::KalshiClient};
use crate::error::ArbitrageError;
use chrono::Utc;

pub fn create_router() -> Router {
    Router::new()
        .route("/arbitrage", get(get_arbitrage_data))
        .layer(CorsLayer::permissive()) // Allow all origins for dev
}

async fn get_arbitrage_data() -> impl IntoResponse {
    // Initialize clients
    let poly_client = PolymarketClient::new();
    let kalshi_client = match KalshiClient::new() {
        Ok(client) => client,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ArbitrageResponse {
                    timestamp: Utc::now(),
                    polymarket: None,
                    kalshi: None,
                    checks: vec![],
                    opportunities: vec![],
                    errors: vec![format!("Failed to initialize Kalshi client: {}", e)],
                })
            );
        }
    };

    // Fetch Data
    let poly_data = match poly_client.fetch_polymarket_data_struct().await {
        Ok(data) => Some(data),
        Err(e) => {
            eprintln!("Polymarket Error: {}", e);
            None
        }
    };

    let kalshi_data = match kalshi_client.fetch_kalshi_data_struct().await {
        Ok(data) => Some(data),
        Err(e) => {
            eprintln!("Kalshi Error: {}", e);
            None
        }
    };

    let mut response = ArbitrageResponse {
        timestamp: Utc::now(),
        polymarket: poly_data.clone(),
        kalshi: kalshi_data.clone(),
        checks: vec![],
        opportunities: vec![],
        errors: vec![],
    };

    if poly_data.is_none() {
        response.errors.push("Polymarket data unavailable".to_string());
    }
    if kalshi_data.is_none() {
        response.errors.push("Kalshi data unavailable".to_string());
    }

    if poly_data.is_none() || kalshi_data.is_none() {
        return (StatusCode::OK, Json(response));
    }

    let poly_data = poly_data.unwrap();
    let kalshi_data = kalshi_data.unwrap();

    // Logic
    let poly_strike = match poly_data.price_to_beat {
        Some(strike) => strike,
        None => {
            response.errors.push("Polymarket Strike is None".to_string());
            return (StatusCode::OK, Json(response));
        }
    };

    let poly_up_cost = poly_data.prices.get("Up").unwrap_or(&0.0);
    let poly_down_cost = poly_data.prices.get("Down").unwrap_or(&0.0);

    let mut kalshi_markets = kalshi_data.markets.clone();
    // Ensure sorted by strike
    kalshi_markets.sort_by(|a, b| a.strike.partial_cmp(&b.strike).unwrap());

    // Find index closest to poly_strike
    let closest_idx = kalshi_markets
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            (a.strike - poly_strike).abs().partial_cmp(&(b.strike - poly_strike).abs()).unwrap()
        })
        .map(|(idx, _)| idx)
        .unwrap_or(0);

    // Select 4 below and 4 above (approx 8-9 markets total)
    // If closest is at index C, we want [C-4, C+5] roughly
    let start_idx = if closest_idx > 4 { closest_idx - 4 } else { 0 };
    let end_idx = (closest_idx + 5).min(kalshi_markets.len());

    let selected_markets = &kalshi_markets[start_idx..end_idx];

    for km in selected_markets {
        let kalshi_strike = km.strike;
        let kalshi_yes_cost = km.yes_ask as f64 / 100.0;
        let kalshi_no_cost = km.no_ask as f64 / 100.0;

        // Only check markets within range (removed previous hardcoded range check)

        let mut check_data = ArbitrageCheck {
            kalshi_strike,
            kalshi_yes: kalshi_yes_cost,
            kalshi_no: kalshi_no_cost,
            check_type: String::new(),
            poly_leg: String::new(),
            kalshi_leg: String::new(),
            poly_cost: 0.0,
            kalshi_cost: 0.0,
            total_cost: 0.0,
            is_arbitrage: false,
            margin: 0.0,
        };

        if poly_strike > kalshi_strike {
            check_data.check_type = "Poly > Kalshi".to_string();
            check_data.poly_leg = "Down".to_string();
            check_data.kalshi_leg = "Yes".to_string();
            check_data.poly_cost = *poly_down_cost;
            check_data.kalshi_cost = kalshi_yes_cost;
            check_data.total_cost = poly_down_cost + kalshi_yes_cost;
        } else if poly_strike < kalshi_strike {
            check_data.check_type = "Poly < Kalshi".to_string();
            check_data.poly_leg = "Up".to_string();
            check_data.kalshi_leg = "No".to_string();
            check_data.poly_cost = *poly_up_cost;
            check_data.kalshi_cost = kalshi_no_cost;
            check_data.total_cost = poly_up_cost + kalshi_no_cost;
        } else {
            // Check 1
            let mut check1 = check_data.clone();
            check1.check_type = "Equal".to_string();
            check1.poly_leg = "Down".to_string();
            check1.kalshi_leg = "Yes".to_string();
            check1.poly_cost = *poly_down_cost;
            check1.kalshi_cost = kalshi_yes_cost;
            check1.total_cost = poly_down_cost + kalshi_yes_cost;

            if check1.total_cost < 1.00 {
                check1.is_arbitrage = true;
                check1.margin = 1.00 - check1.total_cost;
                response.opportunities.push(check1.clone());
            }
            response.checks.push(check1);

            // Check 2
            let mut check2 = check_data.clone();
            check2.check_type = "Equal".to_string();
            check2.poly_leg = "Up".to_string();
            check2.kalshi_leg = "No".to_string();
            check2.poly_cost = *poly_up_cost;
            check2.kalshi_cost = kalshi_no_cost;
            check2.total_cost = poly_up_cost + kalshi_no_cost;

            if check2.total_cost < 1.00 {
                check2.is_arbitrage = true;
                check2.margin = 1.00 - check2.total_cost;
                response.opportunities.push(check2.clone());
            }
            response.checks.push(check2);
            continue; // Skip adding the base check_data
        }

        if check_data.total_cost < 1.00 {
            check_data.is_arbitrage = true;
            check_data.margin = 1.00 - check_data.total_cost;
            response.opportunities.push(check_data.clone());
        }

        response.checks.push(check_data);
    }

    (StatusCode::OK, Json(response))
}