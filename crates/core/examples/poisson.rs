use piet_core::{Bounds, Interval, Mondrian, Stream};

fn main() {
    let unit = Bounds::new(vec![Interval::new(0.0, 1.0).unwrap()]).unwrap();
    let mut stream = Stream::new(2026);
    let runs = 10_000;
    for budget in [1.0, 4.0, 16.0] {
        let cuts: usize = (0..runs)
            .map(|_| {
                Mondrian::sample(unit.clone(), budget, &mut stream)
                    .unwrap()
                    .lines()
                    .len()
            })
            .sum();
        println!(
            "budget {budget:>4}: {:.3} cuts on average",
            cuts as f64 / runs as f64
        );
    }
}
