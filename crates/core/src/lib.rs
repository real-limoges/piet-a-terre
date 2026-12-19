//! Mondrian process: random axis-aligned cuts of a box. Has a budget

mod bounds;
mod mondrian;
mod refusal;
mod rng;

pub use bounds::{Bounds, Interval};
pub use mondrian::{Leaf, Line, Mondrian};
pub use refusal::Refusal;
pub use rng::Stream;
