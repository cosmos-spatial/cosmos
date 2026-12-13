//! 两个原号和真实净距类别同一行交付，不借用原始图元。

use crate::segment_profile::ClearanceMapCost;
use core::cmp::Ordering;
use cosmos_memory::SharedBuffer;

/// 一个命中对。左右编号分别相对于本次输入的两个切片，均从零开始。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RoundSupportClearance {
    pub left_index: u32,
    pub right_index: u32,
    pub relation: Ordering,
}

/// 两批加宽闭支撑的全部跨侧命中。行顺序不作保证。
pub struct RoundSupportClearances {
    pub(super) words: SharedBuffer<u32>,
    pub(super) pairs: u64,
    pub(super) cost: ClearanceMapCost,
}

impl RoundSupportClearances {
    pub fn len(&self) -> usize { self.words.len() / 3 }
    pub fn is_empty(&self) -> bool { self.words.is_empty() }
    pub fn cost(&self) -> ClearanceMapCost { self.cost }
    /// 经闭盒筛选后需要精确判定的跨侧对数。
    pub fn candidate_pairs(&self) -> u64 { self.pairs }

    /// O(1) 按结果行号读取一个命中。越界返回 None。
    pub fn get(&self, index: usize) -> Option<RoundSupportClearance> {
        decode(self.words.as_slice().get(index.checked_mul(3)?..)?)
    }

    /// O(K) 枚举全部 K 个命中。无分配，重复来源分别保留。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = RoundSupportClearance> + '_ {
        self.words.as_slice().chunks_exact(3).map(|row| decode(row).expect("冻结来源对已逐项核验"))
    }
}

pub(super) fn decode(words: &[u32]) -> Option<RoundSupportClearance> {
    let [left_index, right_index, tag, ..] = *words else { return None; };
    let relation = match tag { 0 => Ordering::Less, 1 => Ordering::Equal, _ => return None };
    Some(RoundSupportClearance { left_index, right_index, relation })
}
