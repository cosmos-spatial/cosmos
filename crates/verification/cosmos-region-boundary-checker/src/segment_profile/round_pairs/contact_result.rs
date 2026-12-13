//! 每一对直接接触的原号及普通交最高维。

use crate::segment_profile::ClearanceMapCost;
use cosmos_region_boundary::RegionIntersectionDimension;
use cosmos_memory::SharedBuffer;

/// 两个不同原号的闭材料具有普通交。最高维不描述全部低维成分。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RoundSupportContact {
    /// 同批零基原号，小者在前。
    pub indices: [u32; 2],
    /// 有限点、曲段或面积。空交不列入结果。
    pub dimension: RegionIntersectionDimension,
}

/// 一批加宽闭支撑的全部直接接触。行顺序不作保证。
pub struct RoundSupportContacts {
    pub(super) words: SharedBuffer<u32>,
    pub(super) pairs: u64,
    pub(super) cost: ClearanceMapCost,
}

impl RoundSupportContacts {
    pub fn len(&self) -> usize { self.words.len() / 3 }
    pub fn is_empty(&self) -> bool { self.words.is_empty() }
    pub fn cost(&self) -> ClearanceMapCost { self.cost }
    /// 经闭盒筛选后需要精确判定的无序原号对数。
    pub fn candidate_pairs(&self) -> u64 { self.pairs }

    /// O(1) 按结果行号读取一个命中。越界返回 None。
    pub fn get(&self, index: usize) -> Option<RoundSupportContact> {
        decode(self.words.as_slice().get(index.checked_mul(3)?..)?)
    }

    /// O(K) 枚举全部 K 个命中。无分配，重复来源分别保留。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = RoundSupportContact> + '_ {
        self.words.as_slice().chunks_exact(3).map(|row| decode(row).expect("冻结接触对已逐项核验"))
    }
}

pub(super) fn decode(words: &[u32]) -> Option<RoundSupportContact> {
    use RegionIntersectionDimension::{Area, Curve, Point};
    let [i, j, tag, ..] = *words else { return None; };
    if i >= j { return None; }
    let dimension = match tag { 0 => Point, 1 => Curve, 2 => Area, _ => return None };
    Some(RoundSupportContact { indices: [i, j], dimension })
}
