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

    fn split(&self, at: f64) -> (Interval, Interval) {
        (
            Interval {
                lower: self.lower,
                upper: at,
            },
            Interval {
                lower: at,
                upper: self.upper,
            },
        )
    }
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

    pub(crate) fn split(&self, dim: usize, at: f64) -> (Bounds, Bounds) {
        let (below, above) = self.sides[dim].split(at);
        let mut lower_sides = self.sides.clone();
        lower_sides[dim] = below;
        let mut upper_sides = self.sides.clone();
        upper_sides[dim] = above;
        (Bounds { sides: lower_sides }, Bounds { sides: upper_sides })
    }
}
