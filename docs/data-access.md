# Automatic data source

Reviewed 12 December 2026 using [Frankfurter's official documentation](https://frankfurter.dev/).

The documentation explicitly offers a public no-key API and allows commercial use of its blended rates, reports/exports and caching. It describes daily/reference observations rather than live market quotes. Its public service has no uptime guarantee and can rate-limit abuse. The published examples include `GET /v2/rate/eur/usd` and bounded time series from `GET /v2/rates?from=...&to=...&base=...&quotes=...`.

This plugin uses only the default blended rates. It does not request individual-provider rows, `expand=providers`, or provider endpoints whose underlying licences can differ. Attribution is included even though Frankfurter says it is optional. No data is republished through a Sovra-operated proxy: each approved host fetches its own result and can display it to its paired devices. No credentials, user identity, notes or saved workspace data are sent. The pair and date range are part of the API request.

Frankfurter's FAQ explains that blended figures may shift as underlying publications arrive. Save the observation date and source with any cached result. Do not imply executable bid/ask prices, intraday history, guaranteed availability, or permission to use a different provider's data. The plugin's latest quote and final history point must agree; otherwise it returns an unavailable result rather than mixing snapshots.
