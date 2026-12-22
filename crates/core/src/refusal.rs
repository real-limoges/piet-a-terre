use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    NotFinite,
    EmptyInterval { lower: f64, upper: f64 },
    NoSides,
    NegativeBudget(f64),
    TooManyBlocks { expected: f64, limit: f64 },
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
            Refusal::TooManyBlocks { expected, limit } => write!(
                f,
                "this budget and box would make about {expected} blocks, over the limit of {limit}"
            ),
        }
    }
}

impl std::error::Error for Refusal {}
