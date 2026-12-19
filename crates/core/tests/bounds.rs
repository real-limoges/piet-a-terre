use piet_core::{Bounds, Interval, Refusal};

#[test]
fn an_empty_interval_is_refused() {
    assert_eq!(
        Interval::new(1.0, 1.0),
        Err(Refusal::EmptyInterval {
            lower: 1.0,
            upper: 1.0
        })
    );
    assert_eq!(
        Interval::new(2.0, 1.0),
        Err(Refusal::EmptyInterval {
            lower: 2.0,
            upper: 1.0
        })
    );
}

#[test]
fn a_nan_bound_is_refused() {
    assert_eq!(Interval::new(f64::NAN, 1.0), Err(Refusal::NotFinite));
    assert_eq!(Interval::new(0.0, f64::INFINITY), Err(Refusal::NotFinite));
}

#[test]
fn a_box_needs_a_side() {
    assert_eq!(Bounds::new(vec![]), Err(Refusal::NoSides));
}

#[test]
fn the_canvas_measures_right() {
    let canvas = Bounds::new(vec![
        Interval::new(0.0, 1.0).unwrap(),
        Interval::new(0.0, 1.25).unwrap(),
    ])
    .unwrap();
    assert_eq!(canvas.linear_dimension(), 2.25);
    assert_eq!(canvas.volume(), 1.25);
}
