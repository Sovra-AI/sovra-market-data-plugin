# Sovra market-data plugin

Automatic daily currency reference rates from [Frankfurter](https://frankfurter.dev/), with no account or API key. This separate provider plugin supplies chart data to a Sovra workspace through the host's approved dependency tools. It is not affiliated with Frankfurter.

Open **Plugins**, install `Sovra-AI/sovra-market-data-plugin` and approve its single network address, `api.frankfurter.dev`. A workspace that declares this dependency can install it as part of its own permission review. Open **Skills → Check currency rates** and choose **Try in chat** to insert the installed shortcut. Ask about a pair such as EUR/USD.

Rates are daily reference observations, **not live trading quotes**. The tool provides dated points for a line chart. It provides no equity prices, fabricated OHLC candles, volume, order execution, financial-account access or personalized advice. Yahoo stock-history imports are a separate [Yahoo plugin](https://github.com/Sovra-AI/sovra-yahoo-finance-plugin).

## Tools

- `provider_status {}` describes the configured provider and daily-reference coverage. It makes no request and does not claim the service is currently reachable.
- `market_history {"symbol":"EUR/USD","range":"1mo"}` returns a dated reference quote and daily points. Ranges are `1mo`, `3mo`, `6mo`, `1y` (31, 93, 186, 365 calendar days). One call performs at most two fixed-origin GET requests.

A provider failure returns `status:"unavailable"`, a plain message and no quote. Keep the last chart with its original date and a stale label; never replace failed data with zeroes or samples. No automatic polling is needed for daily data. Cache successful results and do not refresh more often than every five minutes. An explicit retry after failure remains available.

[Contract](docs/contract.md) · [Data access and terms](docs/data-access.md)

## Build and verify

Rust 1.99.1, Node 22+:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/sovra_market_data_plugin.wasm plugin.wasm
node --test tests/wasm.mjs
```

GitHub builds/tests the module and checks the committed `plugin.wasm` against a clean build. The ABI regressions exercise actual WebAssembly with a bounded fake host and invented fixture values. For a deliberate two-request real-provider smoke: `SOVRA_LIVE_SMOKE=1 node tests/live.mjs`.
