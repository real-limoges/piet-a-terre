use piet_core::{Bounds, Interval, Mondrian, Stream};
use piet_wasm::flat;

fn painting(seed: u64) -> Mondrian {
    let canvas = Bounds::new(vec![
        Interval::new(0.0, 1.0).unwrap(),
        Interval::new(0.0, 1.25).unwrap(),
    ])
    .unwrap();
    Mondrian::sample(canvas, 4.0, &mut Stream::new(seed)).unwrap()
}

#[test]
fn cells_come_in_fives_and_cover_the_canvas() {
    let mondrian = painting(2026);
    let blocks = flat::blocks(&mondrian);
    assert_eq!(blocks.len(), 5 * mondrian.leaves().len());
    let (cells, _) = blocks.as_chunks::<5>();
    let area: f64 = cells
        .iter()
        .map(|[x0, y0, x1, y1, _]| (x1 - x0) * (y1 - y0))
        .sum();
    assert!((area - 1.25).abs() < 1e-9, "area {area}");
}

#[test]
fn cuts_are_axis_aligned_and_inside_the_canvas() {
    let lines = flat::lines(&painting(2026));
    let (cuts, _) = lines.as_chunks::<4>();
    for cut in cuts {
        let [x0, y0, x1, y1] = *cut;
        assert!(x0 == x1 || y0 == y1, "{cut:?}");
        assert!(
            (0.0..=1.0).contains(&x0) && (0.0..=1.0).contains(&x1),
            "{cut:?}"
        );
        assert!(
            (0.0..=1.25).contains(&y0) && (0.0..=1.25).contains(&y1),
            "{cut:?}"
        );
    }
}

#[test]
fn tags_survive_the_trip_through_f64() {
    let mondrian = painting(2026);
    let blocks = flat::blocks(&mondrian);
    let (cells, _) = blocks.as_chunks::<5>();
    let tags: Vec<u32> = cells.iter().map(|cell| cell[4] as u32).collect();
    let expected: Vec<u32> = mondrian.leaves().iter().map(|leaf| leaf.tag).collect();
    assert_eq!(tags, expected);
}
