# Polymarket-Kalshi BTC Arbitrage Bot (Rust)

A Rust implementation of a cryptocurrency arbitrage bot that detects price discrepancies between Polymarket and Kalshi prediction markets for Bitcoin price predictions.

## Features

- **Real-time arbitrage detection** between Polymarket and Kalshi BTC markets
- **Web API** for accessing arbitrage data (compatible with the original frontend)
- **Asynchronous architecture** for high performance
- **Comprehensive error handling** and logging
- **Risk-free arbitrage identification** using mathematical strategies

## Architecture

The bot consists of several key components:

- **Arbitrage Logic**: Core algorithm that detects arbitrage opportunities
- **API Clients**: HTTP clients for Polymarket CLOB API, Kalshi API, and Binance price feeds
- **Web Server**: Axum-based REST API serving arbitrage data
- **Market URL Generation**: Dynamic URL generation for current BTC prediction markets

## Arbitrage Strategies

The bot implements three main arbitrage strategies:

1. **Poly Strike > Kalshi Strike**: Buy Polymarket DOWN + Kalshi YES
2. **Poly Strike < Kalshi Strike**: Buy Polymarket UP + Kalshi NO
3. **Equal Strikes**: Check both combinations (DOWN+YES and UP+NO)

## API Endpoints

- `GET /arbitrage` - Returns current arbitrage analysis including:
  - Polymarket data (strike price, up/down costs)
  - Kalshi market data (multiple strike prices, yes/no costs)
  - Arbitrage checks and opportunities
  - Error reporting

## Installation

1. Install Rust: https://rustup.rs/
2. Clone this repository
3. Run `cargo build --release`

## Usage

### Running the Bot

```bash
cargo run --release
```

The bot will:
- Start a web server on `http://0.0.0.0:8000`
- Continuously scan for arbitrage opportunities every second
- Log results to stdout

### API Usage

```bash
curl http://localhost:8000/arbitrage
```

## Dependencies

- `tokio` - Async runtime
- `reqwest` - HTTP client
- `serde` - Serialization
- `chrono` - Date/time handling
- `regex` - Pattern matching
- `axum` - Web framework
- `tracing` - Logging

## Comparison to Python Version

This Rust implementation provides:

- **Better Performance**: Async I/O and zero-cost abstractions
- **Type Safety**: Compile-time guarantees
- **Memory Safety**: No null pointer exceptions or buffer overflows
- **Concurrent Execution**: Both arbitrage scanning and web serving run simultaneously
- **API Compatibility**: Drop-in replacement for the Python backend

## Original Python Version

The original Python implementation can be found at:
https://github.com/CarlosIbCu/polymarket-kalshi-btc-arbitrage-bot

## License

See LICENSE file in the original repository.