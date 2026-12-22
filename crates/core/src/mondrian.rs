use crate::bounds::Division;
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
    let (below, above) = match bounds.split(dim, at) {
        Division::Halves(below, above) => (below, above),
        Division::OnEdge => {
            return Block {
                bounds,
                tag,
                split: Split::Leaf,
            };
        }
    };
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

fn collect_leaves(block: &Block, leaves: &mut Vec<Leaf>) {
    match &block.split {
        Split::Leaf => leaves.push(Leaf {
            bounds: block.bounds.clone(),
            tag: block.tag,
        }),
        Split::Cut(cut) => {
            collect_leaves(&cut.below, leaves);
            collect_leaves(&cut.above, leaves);
        }
    }
}

fn collect_lines(block: &Block, lines: &mut Vec<Line>) {
    match &block.split {
        Split::Leaf => {}
        Split::Cut(cut) => {
            lines.push(Line {
                span: block.bounds.clone(),
                dim: cut.dim,
                at: cut.at,
                time: cut.time,
            });
            collect_lines(&cut.below, lines);
            collect_lines(&cut.above, lines);
        }
    }
}

/// The mean block count of a Mondrian process: the product over sides of one plus budget times length.
fn expected_blocks(bounds: &Bounds, budget: f64) -> f64 {
    bounds
        .sides()
        .iter()
        .map(|side| 1.0 + budget * side.length())
        .product()
}

fn checked_budget(bounds: &Bounds, budget: f64) -> Result<f64, Refusal> {
    if !budget.is_finite() {
        return Err(Refusal::NotFinite);
    }
    if budget < 0.0 {
        return Err(Refusal::NegativeBudget(budget));
    }
    let expected = expected_blocks(bounds, budget);
    if expected > Mondrian::BLOCK_LIMIT {
        return Err(Refusal::TooManyBlocks {
            expected,
            limit: Mondrian::BLOCK_LIMIT,
        });
    }
    Ok(budget)
}

impl Mondrian {
    /// The most blocks a sample may expect to make, so page input cannot freeze the tab.
    pub const BLOCK_LIMIT: f64 = 10_000.0;

    pub fn sample(bounds: Bounds, budget: f64, stream: &mut Stream) -> Result<Self, Refusal> {
        let budget = checked_budget(&bounds, budget)?;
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
        let mut leaves = Vec::new();
        collect_leaves(&self.root, &mut leaves);
        leaves
    }

    pub fn lines(&self) -> Vec<Line> {
        let mut lines = Vec::new();
        collect_lines(&self.root, &mut lines);
        lines
    }
}
