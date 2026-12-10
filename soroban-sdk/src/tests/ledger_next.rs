use crate::{testutils::Ledger as _, Env};

#[test]
fn test_next_increments_sequence_by_one() {
    let e = Env::default();
    for _ in 0..100 {
        let before = e.ledger().sequence();
        e.ledger().next();
        assert_eq!(e.ledger().sequence(), before + 1);
    }
}

#[test]
fn test_next_timestamp_delta_in_range() {
    let e = Env::default();
    for _ in 0..10_000 {
        let before = e.ledger().timestamp();
        e.ledger().next();
        let delta = e.ledger().timestamp() - before;
        assert!((1..=30).contains(&delta), "delta {delta} out of range");
    }
}

#[test]
fn test_next_is_deterministic() {
    let e1 = Env::default();
    let e2 = Env::default();
    for _ in 0..1_000 {
        e1.ledger().next();
        e2.ledger().next();
        assert_eq!(e1.ledger().get(), e2.ledger().get());
    }
}

#[test]
fn test_next_mostly_small_deltas() {
    let e = Env::default();
    let n = 10_000;
    let mut small = 0;
    let mut large = 0;
    for _ in 0..n {
        let before = e.ledger().timestamp();
        e.ledger().next();
        let delta = e.ledger().timestamp() - before;
        if delta <= 5 {
            small += 1;
        } else {
            large += 1;
        }
    }
    // Expect ~95% of deltas in 1..=5, with some long tail above that.
    assert!(small > n * 90 / 100, "small: {small}");
    assert!(large > 0, "large: {large}");
}
