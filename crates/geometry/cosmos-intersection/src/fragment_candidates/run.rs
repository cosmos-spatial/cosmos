use super::{
    bounds::{FragmentBoundsSlot, Geometry, collect_bounds},
    capacity::{FragmentCandidateCapacity, overflow},
    result::FragmentCandidates,
    sweep::{rank_endpoints, sweep},
};
use crate::{
    ContourInput, EventCandidatePair, QualifiedContours,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::{CancellationToken, Result};

/// 候选发现的已初始化借用槽。控制与幅值各自由外层提供并计量。
pub struct FragmentCandidateWorkspace<'w> {
    pub bounds: &'w mut [FragmentBoundsSlot],
    pub events: &'w mut [usize],
    pub tree: &'w mut [usize],
    pub workspace: &'w mut [u32],
}

impl<'w> FragmentCandidateWorkspace<'w> {
    pub(super) fn prefix(self, capacity: &FragmentCandidateCapacity, tree_slots: usize) -> Result<Self> {
        Ok(Self {
            bounds: self.bounds.get_mut(..capacity.bounds_slots()).ok_or_else(invalid)?,
            events: self.events.get_mut(..capacity.event_slots()).ok_or_else(invalid)?,
            tree: self.tree.get_mut(..tree_slots).ok_or_else(invalid)?,
            workspace: self.workspace.get_mut(..capacity.workspace_layout().capacity()).ok_or_else(invalid)?,
        })
    }
}

/// @brief 计算本批闭包围盒候选数，为后续生成精确定容。
/// 复用 `generate_fragment_candidates` 的输入、几何、时间和失败合同；不需要候选槽。
/// `usize` 候选数溢出返回 `RepresentationCapacityExceeded`，失败不返回部分计数。
pub fn count_fragment_candidates(
    contours: &[ContourInput<'_, '_, '_>],
    work: FragmentCandidateWorkspace<'_>,
    capacity: &FragmentCandidateCapacity,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    prepare_fragment_candidates(contours, work, capacity, cancel)?.count(cancel)
}

/// @brief 枚举同批轮廓中紧闭包围盒相交的所有不同原始片段对。
/// @pre 输入在相同单位、坐标系与平面内。允许空批次，每条轮廓非空。
/// 片段满足真实载体及双端点资格，相邻端点精确相等，闭合轮廓首尾亦相等。
/// 容量、已初始化的控制槽和幅值槽覆盖实际输入，所有可写槽独占。
/// @post 闭盒边、角、单点投影上的接触均保留。每对一次，按原出现索引可回溯。
/// 成功只借轮廓和候选前缀，其他槽可复用。先观察取消，成员轮廓为空、相邻或闭合末首
/// 不连通时返回 `ContractMismatch`。短工作区返回 `InternalInvariantViolation`，
/// 对槽不足返回 `RepresentationCapacityExceeded`。
/// 失败无候选视图，已用的槽可脏且可复用，数值与取消错误原传。
/// @complexity N 为片段数，K 为候选数，L 为最大分量位长。最坏时间
/// O((N log(N+1)) L³ + K log(N+1))，控制 O(N+K)，幅值 O(L) 位。
/// @thread_safety 无分配或共享写状态，一组槽在调用期间独占。
pub fn generate_fragment_candidates<'b, 'w, 'p, 'a, 'n, 'd>(
    contours: &'b [ContourInput<'a, 'n, 'd>],
    work: FragmentCandidateWorkspace<'w>,
    pairs: &'p mut [EventCandidatePair],
    capacity: &FragmentCandidateCapacity,
    cancel: CancellationToken<'_>,
) -> Result<FragmentCandidates<'b, 'p, 'a, 'n, 'd>> {
    prepare_fragment_candidates(contours, work, capacity, cancel)?.generate(pairs, cancel)
}

/// 在第一次读取原轮廓时核实完整资格并构造精确轴秩。两个后继访问仅遍历各自的活动树，
/// 避免定容和写对重新排序或核对原片。成功视图同时借用原轮廓和单调用独占控制槽。
/// N 个原片需要 O(N log(N+1)) 次精确盒端比较、O(N) 个控制槽和 O(L) 位独占幅值。
pub fn prepare_fragment_candidates<'b, 'w, 'a, 'n, 'd>(
    contours: &'b [ContourInput<'a, 'n, 'd>],
    work: FragmentCandidateWorkspace<'w>,
    capacity: &FragmentCandidateCapacity,
    cancel: CancellationToken<'_>,
) -> Result<PreparedFragmentCandidates<'b, 'w, 'a, 'n, 'd>> {
    observe(cancel)?;
    let FragmentCandidateWorkspace { bounds, events, tree, workspace } =
        work.prefix(capacity, capacity.tree_slots())?;
    let original = collect_bounds(contours, bounds, workspace, capacity, cancel)?;
    let mut geometry = Geometry { workspace, capacity: &capacity.comparison, cancel };
    let (y, x) = rank_endpoints(bounds, events, &mut geometry, |bound, _, axis, side| {
        bound.coordinate(original.contours(), axis, side)
    })?;
    observe(cancel)?;
    Ok(PreparedFragmentCandidates { original, bounds, events: [y, x], tree })
}

/// 候选 Producer 的有界同步暂存。轴秩和盒来源只供此处定容及写对。
/// 独立 Checker 只能复用原片资格，必须从该原片重新派生盒界。
pub struct PreparedFragmentCandidates<'b, 'w, 'a, 'n, 'd> {
    original: QualifiedContours<'b, 'a, 'n, 'd>,
    bounds: &'w [FragmentBoundsSlot],
    events: [&'w [usize]; 2],
    tree: &'w mut [usize],
}

impl<'b, 'a, 'n, 'd> PreparedFragmentCandidates<'b, '_, 'a, 'n, 'd> {
    /// 遍历活动树得到实际闭盒对数。取消或容量溢出无部分计数。
    pub fn count(&mut self, cancel: CancellationToken<'_>) -> Result<usize> {
        self.scan(cancel, |_, _| Ok(()))
    }

    /// 遍历同一精确轴秩写出闭盒候选，输出只借资格原片及候选前缀。
    pub fn generate<'p>(
        mut self, pairs: &'p mut [EventCandidatePair], cancel: CancellationToken<'_>,
    ) -> Result<FragmentCandidates<'b, 'p, 'a, 'n, 'd>> {
        let used = self.scan(cancel, |index, pair| {
            *pairs.get_mut(index).ok_or_else(overflow)? = pair;
            Ok(())
        })?;
        Ok(FragmentCandidates { original: self.original, pairs: &pairs[..used] })
    }

    fn scan(&mut self, cancel: CancellationToken<'_>, emit: impl FnMut(usize, EventCandidatePair) -> Result<()>) -> Result<usize> {
        observe(cancel)?;
        let used = sweep(self.bounds, self.events, self.tree, cancel, emit)?;
        observe(cancel)?;
        Ok(used)
    }
}
