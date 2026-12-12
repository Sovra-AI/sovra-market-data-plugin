//! Bounded read-only Frankfurter daily reference rates through Sovra's network gate.
mod date;
use serde_json::{Value, json};
const MAX_INPUT: usize = 4096;
#[cfg(target_arch = "wasm32")]
const MAX_RESPONSE: usize = 262_144;
const ORIGIN: &str = "https://api.frankfurter.dev";
const MESSAGE: &str = "Daily reference rates, not live trading quotes.";

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "sovra")]
unsafe extern "C" {
    fn fetch(pointer: *const u8, length: usize) -> i32;
    fn take_reply(pointer: *mut u8);
}

#[derive(Debug, Clone, Copy)]
pub enum Failure {
    Unavailable,
    RateLimited,
    InvalidResponse,
}
impl Failure {
    fn reason(self) -> &'static str {
        match self {
            Self::Unavailable => "provider_unavailable",
            Self::RateLimited => "rate_limited",
            Self::InvalidResponse => "invalid_response",
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn host_get(url: &str) -> Result<Value, Failure> {
    let request =
        json!({"url":url,"method":"GET","headers":{"Accept":"application/json"}}).to_string();
    // SAFETY: the synchronous Sovra import reads this valid request buffer.
    let length = unsafe { fetch(request.as_ptr(), request.len()) };
    let length = usize::try_from(length)
        .ok()
        .filter(|n| *n <= MAX_RESPONSE)
        .ok_or(Failure::InvalidResponse)?;
    let mut response = vec![0; length];
    // SAFETY: this initialized allocation holds exactly the reply length returned by fetch.
    unsafe { take_reply(response.as_mut_ptr()) };
    let reply: Value = serde_json::from_slice(&response).map_err(|_| Failure::InvalidResponse)?;
    if reply.get("error").is_some() {
        return Err(Failure::Unavailable);
    }
    match reply.get("status").and_then(Value::as_u64) {
        Some(200) => {}
        Some(429) => return Err(Failure::RateLimited),
        _ => return Err(Failure::Unavailable),
    }
    let body = reply
        .get("body")
        .and_then(Value::as_str)
        .ok_or(Failure::InvalidResponse)?;
    serde_json::from_str(body).map_err(|_| Failure::InvalidResponse)
}
#[cfg(not(target_arch = "wasm32"))]
fn host_get(_url: &str) -> Result<Value, Failure> {
    Err(Failure::Unavailable)
}

#[unsafe(no_mangle)]
pub extern "C" fn sovra_alloc(length: usize) -> *mut u8 {
    if length > MAX_INPUT {
        return std::ptr::null_mut();
    }
    vec![0; length].leak().as_mut_ptr()
}
/// # Safety
/// Sovra must supply initialized buffers from `sovra_alloc` of the given lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sovra_call(
    name: *const u8,
    name_len: usize,
    args: *const u8,
    args_len: usize,
) -> u64 {
    let result = if name_len > 48 || args_len > MAX_INPUT || name.is_null() || args.is_null() {
        Err("The request is too large or incomplete.".into())
    } else {
        // SAFETY: the host contract supplies initialized, bounded allocations.
        let (name, args) = unsafe {
            (
                std::slice::from_raw_parts(name, name_len),
                std::slice::from_raw_parts(args, args_len),
            )
        };
        answer(name, args, host_get)
    };
    let reply = match result {
        Ok(value) => json!({"text":value.to_string()}),
        Err(error) => json!({"error":error}),
    };
    let bytes = reply.to_string().into_bytes().leak();
    ((bytes.as_ptr() as u64) << 32) | bytes.len() as u64
}

pub fn answer(
    name: &[u8],
    args: &[u8],
    mut get: impl FnMut(&str) -> Result<Value, Failure>,
) -> Result<Value, String> {
    if args.len() > MAX_INPUT {
        return Err("The request is too large.".into());
    }
    let args: Value = serde_json::from_slice(args).map_err(|_| "Provide valid JSON arguments.")?;
    if name == b"provider_status" {
        fields(&args, &[])?;
        return Ok(
            json!({"schema_version":1,"provider":"frankfurter","status":"configured","kind":"daily_reference","message":MESSAGE}),
        );
    }
    if name != b"market_history" {
        return Err("This plugin has no tool by that name.".into());
    }
    fields(&args, &["symbol", "range"])?;
    let symbol = args["symbol"]
        .as_str()
        .ok_or("Choose a currency pair such as EUR/USD.")?;
    let bytes = symbol.as_bytes();
    if bytes.len() != 7
        || bytes[3] != b'/'
        || bytes
            .iter()
            .enumerate()
            .any(|(i, b)| i != 3 && !b.is_ascii_uppercase())
    {
        return Err("Choose a currency pair such as EUR/USD.".into());
    }
    let base = &symbol[..3];
    let quote = &symbol[4..];
    if base == quote {
        return Err("Choose two different currencies.".into());
    }
    let days = match args["range"].as_str() {
        Some("1mo") => 31,
        Some("3mo") => 93,
        Some("6mo") => 186,
        Some("1y") => 365,
        _ => return Err("Choose 1mo, 3mo, 6mo or 1y.".into()),
    };
    let result = history(base, quote, days, &mut get);
    match result {
        Ok(mut value) => {
            value["symbol"] = symbol.into();
            Ok(value)
        }
        Err(failure) => Ok(
            json!({"schema_version":1,"provider":"frankfurter","status":"unavailable","reason":failure.reason(),"symbol":symbol,"points":[],"message":match failure{Failure::RateLimited=>"The rate service is busy. Keep your saved chart and try again later.",Failure::InvalidResponse=>"The rate service returned data that could not be verified. Your saved chart is kept.",Failure::Unavailable=>"Currency rates could not be loaded. Check your connection and try again."}}),
        ),
    }
}
fn fields(value: &Value, allowed: &[&str]) -> Result<(), String> {
    let object = value.as_object().ok_or("Arguments must be an object.")?;
    if object.len() != allowed.len() || object.keys().any(|key| !allowed.contains(&key.as_str())) {
        return Err("Provide exactly the fields listed for this tool.".into());
    }
    Ok(())
}
fn row(value: &Value, base: &str, quote: &str) -> Result<(i64, f64), Failure> {
    if value["base"] != base || value["quote"] != quote {
        return Err(Failure::InvalidResponse);
    }
    let time = value["date"]
        .as_str()
        .and_then(date::parse)
        .ok_or(Failure::InvalidResponse)?;
    let rate = value["rate"]
        .as_f64()
        .filter(|n| n.is_finite() && *n > 0.0 && *n <= 1.0e12)
        .ok_or(Failure::InvalidResponse)?;
    Ok((time, rate))
}
fn history(
    base: &str,
    quote: &str,
    days: i64,
    get: &mut impl FnMut(&str) -> Result<Value, Failure>,
) -> Result<Value, Failure> {
    let latest = get(&format!("{ORIGIN}/v2/rate/{base}/{quote}"))?;
    let (end, price) = row(&latest, base, quote)?;
    let start = end - days * 86400;
    if start < 0 {
        return Err(Failure::InvalidResponse);
    }
    let end_date = date::format(end);
    let start_date = date::format(start);
    let response = get(&format!(
        "{ORIGIN}/v2/rates?from={start_date}&to={end_date}&base={base}&quotes={quote}"
    ))?;
    let rows = response
        .as_array()
        .filter(|rows| !rows.is_empty() && rows.len() <= 366)
        .ok_or(Failure::InvalidResponse)?;
    let mut points = Vec::with_capacity(rows.len());
    let mut previous = -1;
    for value in rows {
        let (time, close) = row(value, base, quote)?;
        if time < start || time > end || time <= previous {
            return Err(Failure::InvalidResponse);
        }
        previous = time;
        points.push(json!({"time":time,"close":close}));
    }
    // A snapshot must not silently mix a newly updated quote with an older final point.
    if previous != end || points.last().and_then(|p| p["close"].as_f64()) != Some(price) {
        return Err(Failure::InvalidResponse);
    }
    Ok(
        json!({"schema_version":1,"provider":"frankfurter","status":"reference","source":"Frankfurter blended reference rates","attribution":"Exchange rates: Frankfurter (frankfurter.dev)","currency":quote,"as_of":end,"source_date":end_date,"points":points,"quote":{"price":price,"time":end},"message":MESSAGE}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Value {
        json!({"date":"2026-12-12","base":"EUR","quote":"USD","rate":1.0823})
    }
    fn run(response: Value) -> Value {
        answer(
            b"market_history",
            br#"{"symbol":"EUR/USD","range":"1mo"}"#,
            |url| {
                Ok(if url.contains("/rate/") {
                    sample()
                } else {
                    response.clone()
                })
            },
        )
        .expect("valid arguments")
    }
    #[test]
    fn complete_reference_series_has_no_fabricated_ohlc() {
        let value = run(json!([sample()]));
        assert_eq!(value["status"], "reference");
        assert_eq!(value["quote"]["price"], 1.0823);
        assert!(value.get("bars").is_none());
        assert!(value["points"][0].get("volume").is_none());
    }
    #[test]
    fn bounds_calls_and_fixed_paths() {
        let mut urls = Vec::new();
        answer(
            b"market_history",
            br#"{"symbol":"EUR/USD","range":"1y"}"#,
            |url| {
                urls.push(url.to_owned());
                Ok(if url.contains("/rate/") {
                    sample()
                } else {
                    json!([sample()])
                })
            },
        )
        .expect("valid");
        assert_eq!(
            urls,
            [
                "https://api.frankfurter.dev/v2/rate/EUR/USD",
                "https://api.frankfurter.dev/v2/rates?from=2025-12-12&to=2026-12-12&base=EUR&quotes=USD"
            ]
        );
    }
    #[test]
    fn rejects_injected_unknown_or_missing_input_before_network() {
        for args in [
            json!({"symbol":"../USD","range":"1mo"}),
            json!({"symbol":"EUR/USD","range":"max"}),
            json!({"symbol":"EUR/USD","range":"1mo","url":"https://other"}),
            json!({"symbol":"USD/USD","range":"1mo"}),
            json!([]),
        ] {
            assert!(
                answer(b"market_history", args.to_string().as_bytes(), |_| panic!(
                    "invalid input made a request"
                ))
                .is_err()
            );
        }
    }
    #[test]
    fn rejects_corrupt_empty_unsorted_oversize_or_mismatched_data() {
        let mut wrong = sample();
        wrong["base"] = "GBP".into();
        let mut null = sample();
        null["rate"] = Value::Null;
        let mut old = sample();
        old["date"] = "2020-01-01".into();
        for response in [
            json!([]),
            json!([sample(), sample()]),
            json!([wrong]),
            json!([null]),
            json!([old]),
            json!(vec![sample(); 367]),
        ] {
            assert_eq!(run(response)["reason"], "invalid_response");
        }
    }
    #[test]
    fn connection_failures_are_explicit_not_zero_quotes() {
        for failure in [
            Failure::Unavailable,
            Failure::RateLimited,
            Failure::InvalidResponse,
        ] {
            let value = answer(
                b"market_history",
                br#"{"symbol":"EUR/USD","range":"1mo"}"#,
                |_| Err(failure),
            )
            .expect("valid");
            assert_eq!(value["status"], "unavailable");
            assert_eq!(value["points"], json!([]));
            assert!(value.get("quote").is_none());
        }
    }
    #[test]
    fn configured_status_does_not_make_network_request() {
        let v = answer(b"provider_status", b"{}", |_| panic!("network")).expect("valid");
        assert_eq!(v["status"], "configured");
    }
}
