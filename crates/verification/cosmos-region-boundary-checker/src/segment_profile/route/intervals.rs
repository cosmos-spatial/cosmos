//! 原路径可行集的核验及周期分量视图。线性真段的首末单元均为包含编号。
use super::{RouteClearanceProfile, RouteDomain, RouteFeasible, RouteInterval};
use crate::error::{capacity_error, observe_at, rejected, require};
use crate::segment_profile::ClearanceCondition;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};

/// 分别列出三种符号允许的关系，不依赖分组生成端的增量状态。
pub(super) fn accepts(rule: ClearanceCondition, value: Ordering) -> bool {
    use ClearanceCondition as C;
    match value {
        Less => matches!(rule, C::StrictlyLess | C::AtMost | C::NotEqual),
        Equal => matches!(rule, C::AtMost | C::Equal | C::AtLeast),
        Greater => matches!(rule, C::StrictlyGreater | C::AtLeast | C::NotEqual),
    }
}

/// @brief 直接核对每个真段及其前方空隙。相邻真段必须至少隔一个假单元。
/// @pre 输入来自同一冻结图。点占偶数号，开区间占奇数号，周期域末单元是开区间。
/// @post 原序全部覆盖、非空、互斥且线性极大。周期粘合只影响已验首尾段的读取。
/// @complexity K 个切点，O(K) 时间和常数游标。只读检查，不另建真假表。
pub(super) fn frozen<T>(
    profile: &RouteClearanceProfile<'_, T>, rule: ClearanceCondition, words: &[u64],
    cells: usize, cancel: CancellationToken<'_>,
) -> Result<()> {
    require(words.len() % 2 == 0)?;
    let check = |i: usize, allowed| {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        let k = profile.get(i / 2).ok_or_else(rejected)?;
        let value = if i % 2 == 0 { k.at() } else { k.after().ok_or_else(rejected)? };
        require(accepts(rule, value) == allowed)
    };
    let mut next = 0;
    for run in words.chunks_exact(2) {
        let start = usize::try_from(run[0]).map_err(|_| rejected())?;
        let end = usize::try_from(run[1]).map_err(|_| rejected())?;
        require(start <= end && end < cells && (next == 0 || start > next))?;
        for i in next..start { check(i, false)?; }
        for i in start..=end { check(i, true)?; }
        next = end.checked_add(1).ok_or_else(capacity_error)?;
    }
    for i in next..cells { check(i, false)?; }
    // 单元总数由实际末行的后继独立核对，避免漏验周期域最后的开区间。
    let last = cells.checked_sub(1).ok_or_else(rejected)?;
    require(last / 2 == profile.len().checked_sub(1).ok_or_else(rejected)?)?;
    let wrap = profile.get(last / 2).ok_or_else(rejected)?.after().is_some();
    require(wrap == (last % 2 == 1) && wrap == (profile.domain == RouteDomain::Loop))
}

impl<T> RouteFeasible<'_, T> {
    pub fn condition(&self) -> ClearanceCondition { self.condition }
}

impl<T, C> RouteFeasible<'_, T, C> {
    /// 在已签发的线性真段中定位。端点数组有序且为包含界，单点的两个端号相同。
    /// 找到首个不小于目标的边界后，相等或位于某段的右界之前即命中。
    pub(super) fn contains_cell(&self, id: usize) -> bool {
        let cells = self.runs.as_slice();
        let i = cells.partition_point(|&x| x < id as u64);
        i % 2 == 1 || cells.get(i) == Some(&(id as u64))
    }

    pub(super) fn includes(&self, hit: &super::RouteLocation<'_, T>) -> Result<bool> {
        let id = hit.group.checked_mul(2).and_then(|n| n.checked_add(usize::from(!hit.event)))
            .ok_or_else(capacity_error)?;
        Ok(self.contains_cell(id))
    }

    pub fn is_empty(&self) -> bool { self.runs.is_empty() }

    /// 只有首点和回到它的开区间都为真，才会跨越切口。单条真段不再与自己合并。
    fn joined(&self) -> bool {
        let words = self.runs.as_slice();
        self.profile.domain == RouteDomain::Loop && words.len() >= 4 && words[0] == 0
            && words[words.len() - 1] / 2 == self.profile.len() as u64 - 1
            && words[words.len() - 1] % 2 == 1
    }

    pub fn len(&self) -> usize { self.runs.len() / 2 - usize::from(self.joined()) }

    /// @brief O(1) 读取一个极大连通分量。越界返回 None，无申请或共享写入。
    /// 周期域首尾两段合并时，合并项排第一，其余项沿原序。整环两端均为首组且闭合。
    pub fn get(&self, index: usize) -> Option<RouteInterval> {
        if index >= self.len() { return None; }
        let words = self.runs.as_slice();
        let joined = index == 0 && self.joined();
        let begin = if joined { words.len() - 2 } else { index.checked_mul(2)? };
        let a = usize::try_from(words[begin]).ok()?;
        let b = usize::try_from(words[index.checked_mul(2)?.checked_add(1)?]).ok()?;
        let n = self.profile.len();
        let end = b.div_ceil(2);
        let full = !joined && a == 0 && end == n;
        Some(RouteInterval {
            start: self.profile.get(a / 2)?,
            end: self.profile.get(if end == n { 0 } else { end })?,
            includes_start: a % 2 == 0,
            includes_end: full || b % 2 == 0,
            wraps: joined || end == n,
            full,
        })
    }

    /// 按分量顺序同步遍历，切点和附加原片身份均按值返回。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = RouteInterval> + '_ {
        (0..self.len()).map(|i| self.get(i).expect("已核验分量"))
    }
}
