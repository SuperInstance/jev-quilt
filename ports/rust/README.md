# jev-quilt (Rust)

An alarm for a number that should stay steady. It compares each reading with the average
of the last few, raises an alarm if it is too far off, and writes every reading to a log
where each entry is linked to the one before.

No dependencies. This is the Rust part of [jev-quilt](https://github.com/SuperInstance/jev-quilt), which is mostly Python.

## Quick start

```toml
[dependencies]
jev-quilt = "0.2"
```

```rust
use jev_quilt::JevCell;

// Compare with the average of the last 3 readings; alarm when more than 0.5 away.
let mut depth = JevCell::new("depth", 3, 0.5).unwrap();

// observe(time, value)
assert_eq!(depth.observe(0, 4.2), Ok(None)); // not enough readings to judge yet
assert_eq!(depth.observe(1, 4.3), Ok(None));
assert_eq!(depth.observe(2, 4.1), Ok(None));
assert_eq!(depth.observe(3, 4.2), Ok(Some(false))); // normal
assert_eq!(depth.observe(4, 2.0), Ok(Some(true))); // alarm
assert!(depth.observe(5, f64::NAN).is_err()); // refused, not stored

assert_eq!(depth.alarms, [4]); // the times of the alarms
assert!(depth.chain.verify()); // the log is intact

// Change an old entry and the log no longer checks out.
depth.chain.entries[0].2 = depth.chain.entries[0].2.replace("4.2", "9.9");
assert!(!depth.chain.verify());
```

`cargo run --example depth_alarm` runs it over a list of depths and prints the log.

## How it works

- **The three answers matter.** `Ok(None)` means "can't tell yet". Don't treat it as "fine".
- **An alarming reading still joins the history**, so if the value really has moved to a new
  level, the alarms stop after a few readings.
- **The log finds accidents, not attackers.** It uses FNV-1a, a quick checksum. Someone who
  changes an entry can work out new checksums, and entries cut off the end are not noticed.
- **Everything stays in memory**: `hist`, `alarms` and `chain` grow with each reading.

## API

| Call | Result |
|---|---|
| `JevCell::new(name, window, floor)` | `Option`: `None` if `window` is 0, or `floor` is negative or not finite |
| `.observe(time: u64, value: f64)` | `Result<Option<bool>, &str>`: alarm, no alarm, can't tell yet, or refused |
| `.hist`, `.alarms` | the readings kept; the alarm times |
| `.chain.entries` | `(hash, parent hash, JSON text)` for each entry |
| `.chain.verify()` | `false` if an entry was changed |
| `.chain.book(kind, json)` | adds your own entry. `json` must already be JSON |
| `fnv1a(text)` | the checksum, the same as in the Python and TypeScript versions |
| `sha256::sha256_hex(bytes)` | SHA-256 as text |

`g20b`, `g20c` and `minijson` exist to check this port against files written by the Python
version. You don't need them for the alarm.

## Where it fits

- [grand-pattern-rs](https://github.com/SuperInstance/grand-pattern-rs) also judges readings by surprise, for eight numbers at a time.
- [newest-only](https://github.com/SuperInstance/newest-only) drops readings that are too old; use it before this one.
- [nmea-journal](https://github.com/SuperInstance/nmea-journal) is a log for boat instrument sentences.

See [CHANGELOG.md](CHANGELOG.md) for changes.

## License

MIT
