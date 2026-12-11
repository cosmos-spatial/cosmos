use super::super::range::Range;
use core::cmp::Ordering;

pub(in crate::algebraic::general::metric) type Id = u32;

#[derive(Clone, Copy)]
pub(in crate::algebraic::general::metric) enum Binary { Add, Sub, Mul }

#[derive(Clone, Copy)]
pub(in crate::algebraic::general::metric) enum Kind {
    Rational { start: u32, length: u32 },
    Binary(Binary, Id, Id),
    Sqrt(Id),
}

impl Kind {
    pub(in crate::algebraic::general::metric) fn children(self) -> [Option<Id>; 2] {
        match self {
            Self::Rational { .. } => [None; 2],
            Self::Binary(_, a, b) => [Some(a), Some(b)],
            Self::Sqrt(r) => [Some(r), None],
        }
    }
}

/// 最大根以节点号排序。根内数节点严格更早，因此消元必降层。
#[derive(Clone, Copy)]
pub(super) struct Node {
    pub(super) kind: Kind,
    pub(super) range: Option<Range>,
    pub(super) top: Option<Id>,
    pub(super) split: Option<[Id; 2]>,
    pub(super) sign: Option<Ordering>,
}
