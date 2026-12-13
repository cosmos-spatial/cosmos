//! 排序只移动目标序号和局部切点号，不移动已核验单对表。

use super::{path::{Batch, Row}, result::ClearanceObstacle, table::Profiles};
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::clearance_map::{self, Id};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 所有目标共享经过逐项核对的首末参数，内部同值组仍保留首个来源的编码。
pub(super) struct Ordered<'l, S: Batch> {
    profiles: Profiles<'l, S>,
    ids: BudgetedScratch<'l, Id>,
    starts: BudgetedScratch<'l, usize>,
}

impl<S: Batch> Ordered<'_, S> {
    pub(super) fn groups(&self) -> usize { self.starts.as_slice().len() - 1 }
    pub(super) fn occurrences(&self) -> usize { self.ids.as_slice().len() }

    pub(super) fn group(&self, index: usize) -> Result<(usize, &[Id], S::Parameter)> {
        let bounds = self.starts.as_slice();
        let start = *bounds.get(index).ok_or_else(rejected)?;
        let end = *bounds.get(index + 1).ok_or_else(rejected)?;
        let rows = self.ids.as_slice().get(start..end).ok_or_else(rejected)?;
        let t = match rows.first() {
            Some(id) => self.knot(*id)?.parameter,
            None => {
                require(self.profiles.len() == 0 && index < 2)?;
                self.profiles.end(index)?
            }
        };
        Ok((start, rows, t))
    }

    pub(super) fn knot(&self, id: Id) -> Result<Row<S::Parameter>> {
        self.profiles.knot(id)
    }

    pub(super) fn before(&self, id: Id) -> Result<Option<core::cmp::Ordering>> {
        if id.local == 0 { return Ok(None); }
        let previous = self.knot(Id { local: id.local - 1, ..id })?;
        Ok(Some(previous.after.ok_or_else(rejected)?))
    }
}

/// @brief 复用同一独占数值区逐来源核验，排序候选交由几何侧生成。
/// @pre 源、全部目标已验证。两端来自原路径。每个目标最多 53 个切点。
/// @post K 个出现逐个核销，保留所有原序号和同位变动，失败不交付部分结果。
/// @complexity N 个目标，J=K−2N 次内部出现。O(N+J log(J+1)) 时间，O(N+J) 临时存储。
pub(super) fn collect<'l, S: Batch, W>(
    ends: [S::Parameter; 2], targets: &[impl Copy + Into<ClearanceObstacle>], ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>, work: &mut W,
    one: impl Fn(ClearanceObstacle, &mut W) -> Result<S::Profile>,
    compare: impl Fn(S::Parameter, S::Parameter, &mut W) -> Result<Ordering>,
) -> Result<Ordered<'l, S>> {
    let construct = ErrorStage::CandidateConstruction;
    let mut profiles = Profiles::<S>::new(ends, targets.len(), ledger)?;
    for (i, &target) in targets.iter().enumerate() {
        observe_at(cancel, construct)?;
        let index = u32::try_from(i).map_err(|_| capacity_error())?;
        let value = one(target.into(), work)?;
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        profiles.push(index, &value)?;
    }

    observe_at(cancel, construct)?;
    // 参数已逐份回读核对。相同编码必为同一位置，两个域端的顺序由有向行程确定。
    // 只有精确分段可能产生内部位置，此时本调用已有独占字区。
    let mut cmp = |a, b| {
        if S::same(a, b) { return Ok(Equal); }
        if S::same(a, ends[0]) && S::same(b, ends[1]) { return Ok(Less); }
        if S::same(a, ends[1]) && S::same(b, ends[0]) { return Ok(Greater); }
        compare(a, b, work)
    };
    let ids = clearance_map::order(
        targets.len(), profiles.interior(), |i| profiles.length(i),
        |a, b| cmp(profiles.knot(a)?.parameter, profiles.knot(b)?.parameter),
        ledger, cancel,
    ).map_err(cancel_at(construct))?;
    let starts = check_order::<S>(&profiles, ids.as_slice(), ledger, cmp, cancel)
        .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    Ok(Ordered { profiles, ids, starts })
}

/// 每个目标的切点严格递增。因此按目标核销下一个局部序号即可验证完整排列。
/// 同值组再要求原序号严格递增，禁止把一个来源的同值出现替换成另一个。
pub(super) fn check_order<'l, S: Batch>(
    profiles: &Profiles<'_, S>, ids: &[Id], ledger: &'l ResourceLedger,
    mut compare: impl FnMut(S::Parameter, S::Parameter) -> Result<Ordering>, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, usize>> {
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel, stage)?;
    let capacity = profiles.interior().checked_add(3).ok_or_else(capacity_error)?;
    let mut starts = BudgetedScratch::try_allocate(ledger, capacity)?;
    starts.push(0)?;
    if profiles.len() == 0 {
        require(ids.is_empty())?;
        starts.push(0)?;
        starts.push(0)?;
        return Ok(starts);
    }
    let mut next = BudgetedScratch::try_allocate_filled(ledger, profiles.len(), 0u8, cancel)?;
    let mut previous = None;
    for (i, &id) in ids.iter().enumerate() {
        observe_at(cancel, stage)?;
        let cursor = next.as_mut_slice().get_mut(id.target as usize).ok_or_else(rejected)?;
        require(*cursor == id.local)?;
        let t = profiles.knot(id)?.parameter;
        *cursor = cursor.checked_add(1).ok_or_else(rejected)?;
        if let Some((prior, target)) = previous {
            match compare(prior, t)? {
                Greater => return Err(rejected()),
                Equal => require(target < id.target)?,
                Less => starts.push(i)?,
            }
        }
        previous = Some((t, id.target));
    }
    for (i, &end) in next.as_slice().iter().enumerate() {
        observe_at(cancel, stage)?;
        require(profiles.length(i)? == end)?;
    }
    require(starts.as_slice().len() >= 2)?;
    starts.push(ids.len())?;
    Ok(starts)
}
