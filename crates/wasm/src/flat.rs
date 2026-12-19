use piet_core::{Bounds, Mondrian};

fn corners(bounds: &Bounds) -> [f64; 4] {
    let x = bounds.sides()[0];
    let y = bounds.sides()[1];
    [x.lower(), y.lower(), x.upper(), y.upper()]
}

pub fn blocks(mondrian: &Mondrian) -> Vec<f64> {
    mondrian
        .leaves()
        .iter()
        .flat_map(|leaf| {
            let [x0, y0, x1, y1] = corners(&leaf.bounds);
            [x0, y0, x1, y1, f64::from(leaf.tag)]
        })
        .collect()
}

pub fn lines(mondrian: &Mondrian) -> Vec<f64> {
    mondrian
        .lines()
        .iter()
        .flat_map(|line| {
            let [x0, y0, x1, y1] = corners(&line.span);
            if line.dim == 0 {
                [line.at, y0, line.at, y1]
            } else {
                [x0, line.at, x1, line.at]
            }
        })
        .collect()
}
