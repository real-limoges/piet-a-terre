use crate::Refusal;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    lower: f64,
    upper: f64,
}

impl Interval {
    pub fn new(lower: f64, upper: f64) -> Result<Self, Refusal> {
        if !lower.is_finite() || !upper.is_finite() {
            return Err(Refusal::NotFinite);
        }
        if lower >= upper {
            return Err(Refusal::EmptyInterval { lower, upper });
        }
        Ok(Self { lower, upper })
    }

    pub fn lower(&self) -> f64 {
        self.lower
    }

    pub fn upper(&self) -> f64 {
        self.upper
    }

    pub fn length(&self) -> f64 {
        self.upper - self.lower
    }

    fn split(&self, at: f64) -> Result<(Interval, Interval), Refusal> {
        Ok((
            Interval::new(self.lower, at)?,
            Interval::new(at, self.upper)?,
        ))
    }
}

/// How a cut divides a box.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Division {
    Halves(Bounds, Bounds),
    /// The cut rounded onto an edge of the side, so one half would be empty.
    OnEdge,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bounds {
    sides: Vec<Interval>,
}

impl Bounds {
    pub fn new(sides: Vec<Interval>) -> Result<Self, Refusal> {
        if sides.is_empty() {
            return Err(Refusal::NoSides);
        }
        Ok(Self { sides })
    }

    pub fn sides(&self) -> &[Interval] {
        &self.sides
    }

    pub fn linear_dimension(&self) -> f64 {
        self.sides.iter().map(Interval::length).sum()
    }

    pub fn volume(&self) -> f64 {
        self.sides.iter().map(Interval::length).product()
    }

    pub(crate) fn split(&self, dim: usize, at: f64) -> Division {
        let Ok((below, above)) = self.sides[dim].split(at) else {
            return Division::OnEdge;
        };
        let mut lower_sides = self.sides.clone();
        lower_sides[dim] = below;
        let mut upper_sides = self.sides.clone();
        upper_sides[dim] = above;
        Division::Halves(Bounds { sides: lower_sides }, Bounds { sides: upper_sides })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_square() -> Bounds {
        Bounds::new(vec![
            Interval::new(0.0, 1.0).unwrap(),
            Interval::new(0.0, 1.0).unwrap(),
        ])
        .unwrap()
    }

    #[test]
    fn a_cut_on_an_edge_makes_no_halves() {
        assert_eq!(unit_square().split(0, 0.0), Division::OnEdge);
        assert_eq!(unit_square().split(1, 1.0), Division::OnEdge);
    }

    #[test]
    fn a_cut_between_floats_makes_no_halves() {
        let thin = Bounds::new(vec![Interval::new(1.0, 1.0 + f64::EPSILON).unwrap()]).unwrap();
        let at = 1.0 + 0.5 * f64::EPSILON;
        assert_eq!(thin.split(0, at), Division::OnEdge);
    }

    #[test]
    fn an_inside_cut_makes_two_halves() {
        let Division::Halves(below, above) = unit_square().split(0, 0.25) else {
            panic!("a cut at 0.25 should divide the unit square");
        };
        assert_eq!(below.sides()[0], Interval::new(0.0, 0.25).unwrap());
        assert_eq!(above.sides()[0], Interval::new(0.25, 1.0).unwrap());
        assert_eq!(below.sides()[1], above.sides()[1]);
    }
}
