use piet_core::{Bounds, Interval, Mondrian, Stream};

fn main() {
    let canvas = Bounds::new(vec![
        Interval::new(0.0, 1.0).unwrap(),
        Interval::new(0.0, 1.25).unwrap(),
    ])
    .unwrap();
    let mondrian = Mondrian::sample(canvas, 4.0, &mut Stream::new(2026)).unwrap();
    let mut lines = mondrian.lines();
    lines.sort_by(|a, b| a.time.total_cmp(&b.time));
    for line in &lines {
        let axis = if line.dim == 0 { "x" } else { "y" };
        println!("t = {:.3}  {axis} = {:.3}", line.time, line.at);
    }
    println!("{} cuts, {} cells", lines.len(), mondrian.leaves().len());
}
