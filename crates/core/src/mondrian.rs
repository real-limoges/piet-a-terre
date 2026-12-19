use crate::{Bounds, Refusal, Stream};

#[derive(Clone, Debug, PartialEq)]
pub struct Mondrian {
    budget: f64,
    root: Block,
}

#[derive(Clone, Debug, PartialEq)]
struct Block {
    bounds: Bounds,
    tag: u32,
    split: Split,
}

#[derive(Clone, Debug, PartialEq)]
enum Split {
    Leaf,
    Cut(Cut),
}

#[derive(Clone, Debug, PartialEq)]
struct Cut {
    dim: usize,
    at: f64,
    time: f64,
    below: Box<Block>,
    above: Box<Block>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Leaf {
    pub bounds: Bounds,
    pub tag: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub span: Bounds,
    pub dim: usize,
    pub at: f64,
    pub time: f64,
}

fn pick_dimension(bounds: &Bounds, stream: &mut Stream) -> usize {
    let target = stream.uniform() * bounds.linear_dimension();
    let mut reached = 0.0;
    for (dim, side) in bounds.sides().iter().enumerate() {
        reached += side.length();
        if target < reached {
            return dim;
        }
    }
    bounds.sides().len() - 1
}

fn grow(bounds: Bounds, tag: u32, born: f64, budget: f64, stream: &mut Stream) -> Block {
    let time = born + stream.exponential(bounds.linear_dimension());
    if time > budget {
        return Block {
            bounds,
            tag,
            split: Split::Leaf,
        };
    }
    let dim = pick_dimension(&bounds, stream);
    let side = bounds.sides()[dim];
    let at = side.lower() + stream.uniform() * side.length();
    let (below, above) = bounds.split(dim, at);
    let below = grow(below, tag, time, budget, stream);
    let above_tag = stream.tag();
    let above = grow(above, above_tag, time, budget, stream);
    Block {
        bounds,
        tag,
        split: Split::Cut(Cut {
            dim,
            at,
            time,
            below: Box::new(below),
            above: Box::new(above),
        }),
    }
}

fn leaves_of(block: &Block) -> Vec<Leaf> {
    match &block.split {
        Split::Leaf => vec![Leaf {
            bounds: block.bounds.clone(),
            tag: block.tag,
        }],
        Split::Cut(cut) => [leaves_of(&cut.below), leaves_of(&cut.above)].concat(),
    }
}

fn lines_of(block: &Block) -> Vec<Line> {
    match &block.split {
        Split::Leaf => Vec::new(),
        Split::Cut(cut) => {
            let line = Line {
                span: block.bounds.clone(),
                dim: cut.dim,
                at: cut.at,
                time: cut.time,
            };
            [vec![line], lines_of(&cut.below), lines_of(&cut.above)].concat()
        }
    }
}

fn checked_budget(budget: f64) -> Result<f64, Refusal> {
    if !budget.is_finite() {
        return Err(Refusal::NotFinite);
    }
    if budget < 0.0 {
        return Err(Refusal::NegativeBudget(budget));
    }
    Ok(budget)
}

impl Mondrian {
    pub fn sample(bounds: Bounds, budget: f64, stream: &mut Stream) -> Result<Self, Refusal> {
        let budget = checked_budget(budget)?;
        let tag = stream.tag();
        let root = grow(bounds, tag, 0.0, budget, stream);
        Ok(Self { budget, root })
    }

    pub fn budget(&self) -> f64 {
        self.budget
    }

    pub fn bounds(&self) -> &Bounds {
        &self.root.bounds
    }

    pub fn leaves(&self) -> Vec<Leaf> {
        leaves_of(&self.root)
    }

    pub fn lines(&self) -> Vec<Line> {
        lines_of(&self.root)
    }
}
