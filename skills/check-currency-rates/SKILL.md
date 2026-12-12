---
name: check-currency-rates
description: Read daily currency reference rates and recent history, such as euros to US dollars, without an account or API key.
metadata:
  sovra-title: Check currency rates
  sovra-example: Show how the euro to US dollar rate changed this month
---

# Check currency rates

1. Identify the two currencies; if either is missing ask for just that detail. Use familiar currency names and convert to codes such as EUR/USD.
2. Call `market_history` with the pair and the requested range, defaulting to `1mo`.
3. Show the reference rate, observation date, currency units and Frankfurter source. These are daily reference observations, not live trading prices or a bank's offered conversion price.
4. On unavailable, preserve previous information with its original date and say it could not be refreshed. Offer a retry; do not invent prices, substitute samples or call arbitrary outside endpoints.
5. Do not place trades or suggest personalized buy/sell decisions. Charting workspaces should draw a line from the supplied points, never invent intraday candles or volume.
