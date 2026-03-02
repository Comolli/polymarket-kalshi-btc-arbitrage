use crate::error::ArbitrageError;
use crate::models::*;
use crate::clients::{polymarket::PolymarketClient, kalshi::KalshiClient};
use chrono::Utc;
use tracing::{info, warn};

pub async fn check_arbitrage() -> Result<(), ArbitrageError> {
    info!("Scanning for arbitrage...");

    // Initialize clients
    let poly_client = PolymarketClient::new();
    let kalshi_client = KalshiClient::new()?;

    // Fetch Data
    let poly_data = match poly_client.fetch_polymarket_data_struct().await {
        Ok(data) => Some(data),
        Err(e) => {
            warn!("Polymarket Error: {}", e);
            None
        }
    };

    let kalshi_data = match kalshi_client.fetch_kalshi_data_struct().await {
        Ok(data) => Some(data),
        Err(e) => {
            warn!("Kalshi Error: {}", e);
            None
        }
    };

    if poly_data.is_none() || kalshi_data.is_none() {
        warn!("Missing data from one or both platforms");
        return Ok(());
    }

    let poly_data = poly_data.unwrap();
    let kalshi_data = kalshi_data.unwrap();

    // Print Polymarket Data
    if let Some(price_to_beat) = poly_data.price_to_beat {
        info!("POLYMARKET | Strike: ${:.2} | Up: ${:.3} | Down: ${:.3}",
              price_to_beat,
              poly_data.prices.get("Up").unwrap_or(&0.0),
              poly_data.prices.get("Down").unwrap_or(&0.0));
    } else {
        warn!("Polymarket Strike is None");
        return Ok(());
    }

    let poly_strike = poly_data.price_to_beat.unwrap();
    let poly_up_cost = poly_data.prices.get("Up").unwrap_or(&0.0);
    let poly_down_cost = poly_data.prices.get("Down").unwrap_or(&0.0);

    if kalshi_data.markets.is_empty() {
        warn!("No Kalshi markets found");
        return Ok(());
    }

    let mut found_arb = false;

    // Find relevant Kalshi markets (closest to Poly strike)
    // We can check ALL of them, but let's focus on the ones around the Poly strike
    // Actually, the user asked to compare Poly Strike vs Kalshi Strike 1, 2, 3.
    // But "1, 2, 3" depends on which ones we fetched.
    // Let's iterate through ALL fetched Kalshi markets and check for arb.

    // Print header for Kalshi
    // info!("KALSHI MARKETS:");

    for km in &kalshi_data.markets {
        let kalshi_strike = km.strike;
        // Kalshi prices are in cents (integer), convert to dollars
        let kalshi_yes_cost = km.yes_ask as f64 / 100.0;
        let kalshi_no_cost = km.no_ask as f64 / 100.0;

        // Only print markets close to Poly strike to avoid spamming?
        // Or print all? User said "show the data it is using".
        // Let's print the ones within a reasonable range (e.g. +/- $2500)
        if (kalshi_strike - poly_strike).abs() < 2500.0 {
            info!("  KALSHI | Strike: ${:.2} | Yes: ${:.2} | No: ${:.2}",
                  kalshi_strike, kalshi_yes_cost, kalshi_no_cost);
        }

        // Logic:

        // Logic:
        // Polymarket "Up" means Price >= Poly_Strike
        // Polymarket "Down" means Price < Poly_Strike

        // Kalshi "Yes" means Price >= Kalshi_Strike
        // Kalshi "No" means Price < Kalshi_Strike

        // Case 1: Poly_Strike > Kalshi_Strike
        // Range: [Kalshi_Strike, Poly_Strike)
        // If Price is in this range:
        //   - Poly is Down (Win)
        //   - Kalshi is Yes (Win)
        // Strategy: Buy Poly Down + Kalshi Yes
        // If Price < Kalshi_Strike: Poly Down (Win), Kalshi Yes (Lose) -> 1 Win
        // If Price >= Poly_Strike: Poly Down (Lose), Kalshi Yes (Win) -> 1 Win
        // If Kalshi_Strike <= Price < Poly_Strike: Both Win -> 2 Wins
        // So MINIMUM payout is $1.00.
        // Risk Free if Cost(Poly Down) + Cost(Kalshi Yes) < 1.00

        if poly_strike > kalshi_strike {
            let total_cost = poly_down_cost + kalshi_yes_cost;
            info!("    [Poly > Kalshi] Checking: Poly Down (${:.3}) + Kalshi Yes (${:.3}) = ${:.3}",
                  poly_down_cost, kalshi_yes_cost, total_cost);

            if total_cost < 1.00 {
                let margin = 1.00 - total_cost;
                info!("!!! ARBITRAGE FOUND !!!");
                info!("Type: Poly Strike ({:.0}) > Kalshi Strike ({:.0})", poly_strike, kalshi_strike);
                info!("Strategy: Buy Poly DOWN + Kalshi YES");
                info!("Total Cost: ${:.3}", total_cost);
                info!("Min Payout: $1.00");
                info!("Risk-Free Profit: ${:.3} per unit", margin);
                found_arb = true;
            }
        }

        // Case 2: Poly_Strike < Kalshi_Strike
        else if poly_strike < kalshi_strike {
            let total_cost = poly_up_cost + kalshi_no_cost;
            info!("    [Poly < Kalshi] Checking: Poly Up (${:.3}) + Kalshi No (${:.3}) = ${:.3}",
                  poly_up_cost, kalshi_no_cost, total_cost);

            if total_cost < 1.00 {
                let margin = 1.00 - total_cost;
                info!("!!! ARBITRAGE FOUND !!!");
                info!("Type: Poly Strike ({:.0}) < Kalshi Strike ({:.0})", poly_strike, kalshi_strike);
                info!("Strategy: Buy Poly UP + Kalshi NO");
                info!("Total Cost: ${:.3}", total_cost);
                info!("Min Payout: $1.00");
                info!("Risk-Free Profit: ${:.3} per unit", margin);
                found_arb = true;
            }
        }

        // Case 3: Poly_Strike == Kalshi_Strike
        else {
            // Check Pair 1: Poly Down + Kalshi Yes
            let cost1 = poly_down_cost + kalshi_yes_cost;
            info!("    [Poly == Kalshi] Checking: Poly Down (${:.3}) + Kalshi Yes (${:.3}) = ${:.3}",
                  poly_down_cost, kalshi_yes_cost, cost1);

            if cost1 < 1.00 {
                let margin = 1.00 - cost1;
                info!("!!! ARBITRAGE FOUND !!!");
                info!("Type: Equal Strikes ({:.0})", poly_strike);
                info!("Strategy: Buy Poly DOWN + Kalshi YES");
                info!("Total Cost: ${:.3}", cost1);
                info!("Risk-Free Profit: ${:.3} per unit", margin);
                found_arb = true;
            }

            // Check Pair 2: Poly Up + Kalshi No
            let cost2 = poly_up_cost + kalshi_no_cost;
            info!("    [Poly == Kalshi] Checking: Poly Up (${:.3}) + Kalshi No (${:.3}) = ${:.3}",
                  poly_up_cost, kalshi_no_cost, cost2);

            if cost2 < 1.00 {
                let margin = 1.00 - cost2;
                info!("!!! ARBITRAGE FOUND !!!");
                info!("Type: Equal Strikes ({:.0})", poly_strike);
                info!("Strategy: Buy Poly UP + Kalshi NO");
                info!("Total Cost: ${:.3}", cost2);
                info!("Risk-Free Profit: ${:.3} per unit", margin);
                found_arb = true;
            }
        }
    }

    if !found_arb {
        info!("No risk-free arbitrage found.");
    }
    info!("{}", "-".repeat(50));

    Ok(())
}