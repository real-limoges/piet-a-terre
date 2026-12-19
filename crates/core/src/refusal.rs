use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    NotFinite,
    EmptyInterval { lower: f64, upper: f64 },
    NoSides,
    NegativeBudget(f64),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NotFinite => write!(f, "a bound or budget is not a finite number"),
            Refusal::EmptyInterval { lower, upper } => {
                write!(f, "the interval from {lower} to {upper} is empty")
            }
            Refusal::NoSides => write!(f, "a box needs at least one side"),
            Refusal::NegativeBudget(budget) => write!(f, "the budget {budget} is negative"),
        }
    }
}

impl std::error::Error for Refusal {}
