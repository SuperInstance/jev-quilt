use jev_quilt::JevCell;

#[test]
fn a_nan_reading_does_not_disable_alarms() {
    let mut c = JevCell::new("k", 4, 0.5).unwrap();
    for t in 0..4 {
        assert_eq!(c.observe(t, 0.0), Ok(None));
    }
    assert!(c.observe(4, f64::NAN).is_err());
    assert!(c.observe(5, f64::INFINITY).is_err());
    assert_eq!(c.observe(6, 9.0), Ok(Some(true)));
    assert_eq!((c.hist.len(), c.chain.entries.len()), (5, 5));
}

#[test]
fn a_cell_that_can_never_alarm_is_refused() {
    assert!(JevCell::new("k", 0, 0.1).is_none());
    assert!(JevCell::new("k", 4, f64::NAN).is_none());
    assert!(JevCell::new("k", 4, -1.0).is_none());
}

#[test]
fn names_are_escaped() {
    let mut c = JevCell::new("a\"b", 1, 0.1).unwrap();
    c.observe(0, 1.0).unwrap();
    c.chain.book("x\"y", "1");
    assert!(c.chain.entries[0].2.contains(r#""cell":"a\"b""#));
    assert!(c.chain.entries[1].2.contains(r#""kind":"x\"y""#));
    assert!(c.chain.verify());
}

/// The alarm against a plain restatement of the rule, on random readings.
#[test]
fn alarms_match_a_plain_mean() {
    let mut x = 9u64;
    for _ in 0..300 {
        let window = 1 + (x % 5) as usize;
        let mut c = JevCell::new("k", window, 2.0).unwrap();
        let mut seen: Vec<f64> = Vec::new();
        for t in 0..20 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let v = (x % 9) as f64;
            let want = (seen.len() >= window).then(|| {
                let last: f64 = seen.iter().rev().take(window).sum();
                (v - last / window as f64).abs() > 2.0
            });
            assert_eq!(c.observe(t, v), Ok(want));
            seen.push(v);
        }
    }
}
