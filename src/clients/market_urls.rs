use crate::error::ArbitrageError;
use crate::models::MarketUrls;
use chrono::{DateTime, Utc, TimeZone, Datelike, Timelike, FixedOffset};

pub fn get_current_market_urls() -> Result<MarketUrls, ArbitrageError> {
    let now = Utc::now();

    // Target time is the current full hour
    let target_time = now
        .with_minute(0)
        .unwrap()
        .with_second(0)
        .unwrap()
        .with_nanosecond(0)
        .unwrap();

    let polymarket_url = generate_polymarket_url(target_time);

    // Kalshi seems to use the *next* hour for the current market identifier
    let kalshi_target_time = target_time + chrono::Duration::hours(1);
    let kalshi_url = generate_kalshi_url(kalshi_target_time);

    // Convert to Eastern Time for display
    let et_offset = FixedOffset::west_opt(5 * 3600).unwrap(); // EST is UTC-5
    let target_time_et = target_time.with_timezone(&et_offset);

    Ok(MarketUrls {
        polymarket: polymarket_url,
        kalshi: kalshi_url,
        target_time_utc: target_time,
        target_time_et,
    })
}

fn generate_polymarket_url(target_time: DateTime<Utc>) -> String {
    let slug = generate_polymarket_slug(target_time);
    format!("https://polymarket.com/event/{}", slug)
}

fn generate_polymarket_slug(target_time: DateTime<Utc>) -> String {
    // Convert to Eastern Time
    let et_offset = FixedOffset::west_opt(5 * 3600).unwrap(); // EST is UTC-5
    let et_time = target_time.with_timezone(&et_offset);

    let month = match et_time.month() {
        1 => "january",
        2 => "february",
        3 => "march",
        4 => "april",
        5 => "may",
        6 => "june",
        7 => "july",
        8 => "august",
        9 => "september",
        10 => "october",
        11 => "november",
        12 => "december",
        _ => "unknown",
    };

    let day = et_time.day();

    // Hour formatting: 12-hour format with am/pm, lowercase, no leading zero for single digits
    let hour_24 = et_time.hour();
    let hour_12 = if hour_24 == 0 { 12 } else if hour_24 > 12 { hour_24 - 12 } else { hour_24 };
    let am_pm = if hour_24 >= 12 { "pm" } else { "am" };

    format!("bitcoin-up-or-down-{}-{}-{}{}-et", month, day, hour_12, am_pm)
}

fn generate_kalshi_url(target_time: DateTime<Utc>) -> String {
    let slug = generate_kalshi_slug(target_time);
    format!("https://kalshi.com/markets/kxbtcd/bitcoin-price-abovebelow/{}", slug)
}

fn generate_kalshi_slug(target_time: DateTime<Utc>) -> String {
    // Convert to Eastern Time
    let et_offset = FixedOffset::west_opt(5 * 3600).unwrap(); // EST is UTC-5
    let et_time = target_time.with_timezone(&et_offset);

    let year = et_time.year() % 100; // 2-digit year
    let month = match et_time.month() {
        1 => "jan",
        2 => "feb",
        3 => "mar",
        4 => "apr",
        5 => "may",
        6 => "jun",
        7 => "jul",
        8 => "aug",
        9 => "sep",
        10 => "oct",
        11 => "nov",
        12 => "dec",
        _ => "unk",
    };

    let day = et_time.day();
    let hour = et_time.hour();

    format!("kxbtcd-{:02}{}{:02}{:02}", year, month, day, hour)
}