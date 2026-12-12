# Provider contract 1

Plugin ID: `io.github.sovra-ai.sovra-market-data-plugin`.
Repository: `Sovra-AI/sovra-market-data-plugin`.
API 2 bundle: root `sovra-plugin.json` + `plugin.wasm`.
Version 1.0.0 is declared in `sovra-dependencies.json`.
Network capability: `api.frankfurter.dev` only, GET requests to fixed `/v2/rate/` and `/v2/rates` paths.

Tool success uses the standard `{"text":"<JSON>"}` ABI envelope. Incorrect input returns `{"error":"plain-language message"}`. `market_history` requires exactly `symbol` (two uppercase three-letter codes separated by `/`) and `range` (`1mo`,`3mo`,`6mo`,`1y`). Unknown fields, identical currencies and path/query injection are rejected before any request.

Example result (illustrative numbers, not a current quote):

```json
{"schema_version":1,"provider":"frankfurter","status":"reference","source":"Frankfurter blended reference rates","attribution":"Exchange rates: Frankfurter (frankfurter.dev)","symbol":"EUR/USD","currency":"USD","as_of":1797033600,"source_date":"2026-12-12","points":[{"time":1797033600,"close":1.0823}],"quote":{"price":1.0823,"time":1797033600},"message":"Daily reference rates, not live trading quotes."}
```

`time` and `as_of` are UTC Unix seconds at the observation date, not receipt timestamps. `price`/`close` are units of quote currency per one base currency. Points are strictly chronological and unique, positive finite numbers, at most 366, within the requested date window. No candles or volume are returned. Use a line chart; never manufacture open/high/low/volume.

A structured unavailable result contains `status:"unavailable"`, `reason` (`provider_unavailable`,`rate_limited`,`invalid_response`), `symbol`, `points:[]` and a clear `message`; it omits `quote` entirely. Consumers preserve prior successful data with the prior date, label it stale and offer retry. No retry loops. Do not treat `provider_status`'s `status:"configured"` as live connectivity evidence.

The module has no filesystem, clock, secrets, persistent cache, transaction API or arbitrary URL input. The latest source date anchors the historical range. Sovra enforces host allowlisting, DNS protections, request timeout and response limits. The provider additionally limits each host response to 256 KiB and each request to two fetches. Save/cache coordination belongs to the workspace; it must not refresh daily data on every render.
