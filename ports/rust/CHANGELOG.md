# Changelog (Rust port)

## 0.2.0

- A NaN reading no longer turns later alarms off. It is now refused.
- A window of 0 or a bad floor is refused instead of silently never alarming.
- Names and kinds are escaped, so receipts stay valid JSON.
- Breaking: `JevCell::new` returns `Option`; `observe` returns `Result<Option<bool>, _>`.
- The description no longer says "exact-rational": the cell uses `f64`.
