//! 由片段类别确定的载体构造容量分支。
use crate::{
    LineCircleCapacity,
    pair_capacity::{CirclePairCapacity, LinePairCapacity},
};

pub(crate) enum PairConstruction {
    Lines(LinePairCapacity),
    Mixed(LineCircleCapacity),
    Circles(CirclePairCapacity),
}
