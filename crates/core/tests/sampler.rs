use piet_core::{Bounds, Interval, Mondrian, Refusal, Stream};

fn canvas() -> Bounds {
    Bounds::new(vec![
        Interval::new(0.0, 1.0).unwrap(),
        Interval::new(0.0, 1.25).unwrap(),
    ])
    .unwrap()
}

fn painting(seed: u64) -> Mondrian {
    Mondrian::sample(canvas(), 4.0, &mut Stream::new(seed)).unwrap()
}

#[test]
fn one_seed_gives_one_painting() {
    assert_eq!(painting(2026), painting(2026));
    assert_ne!(painting(2026), painting(2027));
}

#[test]
fn the_leaves_tile_the_canvas() {
    for seed in 0..50 {
        let leaves = painting(seed).leaves();
        let area: f64 = leaves.iter().map(|leaf| leaf.bounds.volume()).sum();
        assert!((area - 1.25).abs() < 1e-9, "seed {seed}: area {area}");
    }
}

#[test]
fn every_cut_makes_one_more_leaf() {
    for seed in 0..50 {
        let mondrian = painting(seed);
        assert_eq!(mondrian.leaves().len(), mondrian.lines().len() + 1);
    }
}

#[test]
fn cut_times_fall_inside_the_budget() {
    for seed in 0..50 {
        for line in painting(seed).lines() {
            assert!(line.time > 0.0 && line.time <= 4.0, "seed {seed}: {line:?}");
        }
    }
}

#[test]
fn every_cut_lies_inside_its_block() {
    for seed in 0..50 {
        for line in painting(seed).lines() {
            let side = line.span.sides()[line.dim];
            assert!(
                side.lower() < line.at && line.at < side.upper(),
                "seed {seed}: {line:?}"
            );
        }
    }
}

#[test]
fn a_zero_budget_makes_no_cuts() {
    let mondrian = Mondrian::sample(canvas(), 0.0, &mut Stream::new(2026)).unwrap();
    assert!(mondrian.lines().is_empty());
    assert_eq!(mondrian.leaves().len(), 1);
}

#[test]
fn a_bad_budget_is_refused() {
    let mut stream = Stream::new(2026);
    assert_eq!(
        Mondrian::sample(canvas(), -1.0, &mut stream),
        Err(Refusal::NegativeBudget(-1.0))
    );
    assert_eq!(
        Mondrian::sample(canvas(), f64::NAN, &mut stream),
        Err(Refusal::NotFinite)
    );
}
