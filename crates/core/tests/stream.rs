use piet_core::Stream;

#[test]
fn one_seed_gives_one_sequence() {
    let mut first = Stream::new(2026);
    let mut second = Stream::new(2026);
    for _ in 0..1000 {
        assert_eq!(first.uniform().to_bits(), second.uniform().to_bits());
        assert_eq!(first.tag(), second.tag());
    }
}

#[test]
fn uniform_stays_inside_the_open_interval() {
    let mut stream = Stream::new(2026);
    for _ in 0..100_000 {
        let u = stream.uniform();
        assert!(u > 0.0 && u < 1.0, "{u}");
    }
}

#[test]
fn exponential_is_positive_and_finite() {
    let mut stream = Stream::new(2026);
    for _ in 0..100_000 {
        let wait = stream.exponential(2.25);
        assert!(wait > 0.0 && wait.is_finite(), "{wait}");
    }
}

#[test]
fn different_seeds_differ() {
    let mut first = Stream::new(2026);
    let mut second = Stream::new(2027);
    assert_ne!(first.tag(), second.tag());
}
