use super::exterior::Seed;

/// 每条查询的完整原边域或已证局部域。外部树的种子只标识原叶及整数上界。
#[derive(Clone, Copy)]
pub(super) enum Scope {
    Full,
    Hole(usize),
    Exterior(Seed),
}

impl Scope {
    pub(super) fn select(hole: Option<usize>, seed: Option<Seed>) -> Self {
        if let Some(seed) = seed { Self::Exterior(seed) }
        else if let Some(hole) = hole { Self::Hole(hole) }
        else { Self::Full }
    }
}
