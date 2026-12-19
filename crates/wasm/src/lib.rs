//! Page view of `piet-core`. Flat arrays of numbers in, flat arrays out

pub mod flat;

use piet_core::{Bounds, Interval, Mondrian, Stream};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Painting(Mondrian);

#[wasm_bindgen]
impl Painting {
    #[wasm_bindgen(constructor)]
    pub fn new(
        composition: u32,
        width: f64,
        height: f64,
        budget: f64,
    ) -> Result<Painting, JsError> {
        let canvas = Bounds::new(vec![
            Interval::new(0.0, width)?,
            Interval::new(0.0, height)?,
        ])?;
        let mondrian = Mondrian::sample(canvas, budget, &mut Stream::new(u64::from(composition)))?;
        Ok(Painting(mondrian))
    }

    pub fn blocks(&self) -> Vec<f64> {
        flat::blocks(&self.0)
    }

    pub fn lines(&self) -> Vec<f64> {
        flat::lines(&self.0)
    }
}
