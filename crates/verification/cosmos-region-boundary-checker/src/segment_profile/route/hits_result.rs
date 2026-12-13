//! 按原目标顺序读取整条路径的阈值命中。两个输入切片只借用，不复制路径。

use super::{RouteDomain, RoutePiece};
use crate::segment_profile::{ClearanceMapCost, ClearanceObstacle};
use core::cmp::Ordering::{self, Equal, Less};
use cosmos_memory::SharedBuffer;

/// 一个目标在全路径的最小距离相对于自身阈值的比较，及首个出现这种关系的片号。
/// 片号见证该比较类别，不保证达到全程最小距离。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteClearanceHit {
    pub target_index: u32,
    pub piece_index: u32,
    pub relation: Ordering,
}

pub(super) fn decode(words: &[u64], index: usize) -> Option<RouteClearanceHit> {
    let [ids, state, ..] = *words.get(index.checked_mul(2)?..)? else { return None; };
    let relation = match state { 0 => Less, 1 => Equal, _ => return None };
    Some(RouteClearanceHit { target_index: (ids >> 32) as u32, piece_index: ids as u32, relation })
}

/// 圆焊盘用整纳米中心和直径表示，按其独立的整纳米净距下限参与查询。
#[derive(Clone, Copy)]
pub struct RoutePadTarget {
    pub center: cosmos_pointset_checker::Point,
    pub diameter_nm: u32,
    pub threshold_nm: u64,
}

/// 圆端走线的材料净距命中，绑定整条走线的线宽和原焊盘切片。
pub type RoutePadClearanceHits<'a> = RouteClearanceHits<'a, RoutePadTarget, u32>;

/// 整条等宽走线与一批异宽材料目标的净距命中，保留每项的原始支撑和直径。
pub type RouteRoundClearanceHits<'a> = RouteClearanceHits<'a, crate::segment_profile::RoundClearanceTarget, u32>;

/// 距离曾低于或等于阈值的全部原目标。重复目标分别给出，顺序与输入一致。
pub struct RouteClearanceHits<'a, T = ClearanceObstacle, W = ()> {
    pub(super) pieces: &'a [RoutePiece],
    pub(super) domain: RouteDomain,
    pub(super) targets: &'a [T],
    pub(super) width: W,
    pub(super) words: SharedBuffer<u64>,
    pub(super) pairs: u64,
    pub(super) cost: ClearanceMapCost,
}

impl<T> RouteClearanceHits<'_, T, u32> {
    pub fn width_nm(&self) -> u32 { self.width }
}

impl<'a, T, W> RouteClearanceHits<'a, T, W> {
    pub fn targets(&self) -> &'a [T] { self.targets }
    pub fn pieces(&self) -> &'a [RoutePiece] { self.pieces }
    pub fn domain(&self) -> RouteDomain { self.domain }
    pub fn cost(&self) -> ClearanceMapCost { self.cost }
    /// 实际进入窄判的异组闭盒交对数。保守盒可能相交而真实支撑没有命中。
    pub fn candidate_pairs(&self) -> u64 { self.pairs }
    pub fn len(&self) -> usize { self.words.len() / 2 }
    pub fn is_empty(&self) -> bool { self.words.is_empty() }

    /// O(1) 读取第 index 个命中，不申请存储。目标号与结果号不同。
    pub fn get(&self, index: usize) -> Option<RouteClearanceHit> {
        decode(self.words.as_slice(), index)
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = RouteClearanceHit> + '_ {
        (0..self.len()).map(|i| self.get(i).expect("逐目标命中已核对"))
    }
}
