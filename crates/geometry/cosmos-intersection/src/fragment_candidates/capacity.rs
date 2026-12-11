use super::bounds::FragmentBoundsSlot;
use crate::overlap_preflight::invalid;
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{QuadraticComparisonCapacity, quadratic_comparison_capacity};
use core::alloc::Layout;

/// 扫描控制槽与精确幅值的受检容量。候选输出槽按调用者预算单独提供。
pub struct FragmentCandidateCapacity {
    pub(super) h: u64,
    pub(super) e: u64,
    pub(super) comparison: QuadraticComparisonCapacity,
    sources: usize,
    events: usize,
    tree: usize,
}

impl FragmentCandidateCapacity {
    pub fn bounds_slots(&self) -> usize {
        self.sources
    }

    /// 两份等长轴端点索引合计占用的 `usize` 槽数。
    pub fn event_slots(&self) -> usize {
        self.events
    }

    pub fn tree_slots(&self) -> usize {
        self.tree
    }

    /// 两侧扫描分别持有一棵同秩域的活动树，返回树槽合计。
    pub fn cross_tree_slots(&self) -> Result<usize> {
        let slots = self.tree.checked_mul(2).ok_or_else(overflow)?;
        Layout::array::<usize>(slots).map_err(|_| overflow())?;
        Ok(slots)
    }

    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.comparison.amplitude_layout()
    }
}

/// @brief 按原始片段出现数 N 及其实际分量位长规划扫描存储。
/// @pre H/E 均为正，分别覆盖载体及端点分子的幅值和分母位长。
/// @complexity O(1) 规划，4N 个轴端点索引、O(N) 个树节点和 O(max(H,E)) 位幅值。
/// 所有规模及布局受检，无申请。候选对数不参与规划，额外控制对象和对齐由外层计量。
pub fn fragment_candidate_capacity(
    sources: usize,
    carrier_max_bits: u64,
    endpoint_max_bits: u64,
) -> Result<FragmentCandidateCapacity> {
    let (h, e) = (carrier_max_bits, endpoint_max_bits);
    if h == 0 || e == 0 {
        return Err(invalid());
    }
    let comparison = quadratic_comparison_capacity(h.max(e))?;
    let events = sources.checked_mul(4).ok_or_else(overflow)?;
    let tree = if sources == 0 {
        0
    } else {
        (events / 2)
            .checked_next_power_of_two()
            .and_then(|leaves| leaves.checked_mul(2))
            .ok_or_else(overflow)?
    };
    Layout::array::<FragmentBoundsSlot>(sources).map_err(|_| overflow())?;
    Layout::array::<usize>(events).map_err(|_| overflow())?;
    Layout::array::<usize>(tree).map_err(|_| overflow())?;
    Ok(FragmentCandidateCapacity {
        h,
        e,
        comparison,
        sources,
        events,
        tree,
    })
}

pub(super) fn overflow() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}
