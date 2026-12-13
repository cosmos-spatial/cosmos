//! 倍坐标闭盒。稠密编号用于核销，左右两组的原始编号用于材料查询与结果。

use crate::clearance_bounds::verify_support_box;
use crate::closed_boxes::{Orders, Source};
use crate::closed_counts;
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use crate::segment_profile::{RoundSupport, route::walk_hits};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::clearance_bounds::Bounds;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 按两侧原序收集非空材料。一切真实命中的中心距离 D 均满足 2D≤d₁+d₂+2s。
/// @pre 输入已校验，s≤3×10⁹ nm。计数对应左右两侧正直径出现数，均不为零。
/// @post 回调仅接收闭盒相交的跨侧原号。失败或取消后调用者必须丢弃临时行。
/// @complexity N 项、B 对，O((N+B) log(N+1)) 时间，O(N) 独占暂存，不保存 B 个对。
pub(super) fn visit(
    input: [&[RoundSupport]; 2], counts: [usize; 2], threshold: u32,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, mut emit: impl FnMut([u32; 2]) -> Result<()>,
) -> Result<u64> {
    let len = counts[0].checked_add(counts[1]).ok_or_else(capacity_error)?;
    let mut ids = BudgetedScratch::try_allocate(ledger, len)?;
    let mut sources = BudgetedScratch::try_allocate(ledger, len)?;
    for side in input {
        let start = ids.as_slice().len();
        for (j, t) in side.iter().enumerate() {
            observe_at(cancel, ErrorStage::CandidateConstruction)?;
            if t.diameter_nm == 0 { continue; }
            let b = Bounds::support(t.support);
            let pad = i64::from(t.diameter_nm) + i64::from(threshold);
            // 原盒绝对值 ≤4×10⁹，倍坐标扩张后的绝对值 ≤15,294,967,295。
            let bounds = [2*b.low[0]-pad, 2*b.high[0]+pad, 2*b.low[1]-pad, 2*b.high[1]+pad];
            let index = ids.as_slice().len() - start;
            sources.push(Source { index, bounds })?;
            ids.push(u32::try_from(j).map_err(|_| capacity_error())?)?;
        }
    }
    let mut order = Orders::from_sources(sources, counts[0], ledger, cancel)
        .map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let (a, b) = order.sources.as_slice().split_at_checked(order.split).ok_or_else(rejected)?;
    let (left, right) = ids.as_slice().split_at_checked(order.split).ok_or_else(rejected)?;
    check(input[0], threshold, a, left, cancel)?;
    check(input[1], threshold, b, right, cancel)?;
    let mut expected = closed_counts::expected(&order, ledger, cancel).map_err(validate)?;
    walk_hits(&mut order, expected.as_mut_slice(), cancel, |[i, j]| {
        emit([*left.get(i).ok_or_else(rejected)?, *right.get(j).ok_or_else(rejected)?])
    }).map_err(validate)
}

/// 逐原号收回半径与下限，检查还原的整纳米盒确实包含原始支撑。原号跳过且仅跳过零直径。
fn check(
    input: &[RoundSupport], threshold: u32, sources: &[Source], ids: &[u32], cancel: CancellationToken<'_>,
) -> Result<()> {
    require(ids.len() == sources.len())?;
    let mut dense = 0;
    for (index, item) in input.iter().enumerate() {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        if item.diameter_nm == 0 { continue; }
        require(ids.get(dense).copied().map(|i| i as usize) == Some(index))?;
        let s = sources.get(dense).ok_or_else(rejected)?;
        require(s.index == dense)?;
        let pad = i64::from(item.diameter_nm) + i64::from(threshold);
        let mut b = Bounds { low: [0; 2], high: [0; 2] };
        for axis in [0, 1] {
            let lo = s.bounds[axis*2].checked_add(pad).ok_or_else(rejected)?;
            let hi = s.bounds[axis*2+1].checked_sub(pad).ok_or_else(rejected)?;
            require(lo % 2 == 0 && hi % 2 == 0 && lo <= hi)?;
            b.low[axis] = lo / 2;
            b.high[axis] = hi / 2;
        }
        verify_support_box(b, item.support)?;
        dense += 1;
    }
    require(dense == sources.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::ClearanceSupport;
    use cosmos_foundation::ErrorCode;
    use cosmos_pointset_checker::{Point, RawPoint32};

    #[test]
    fn check_the_actual_source_even_if_the_count_matches() {
        let at = Point::try_from_i32(RawPoint32::new(-2, 0)).unwrap();
        let value = RoundSupport { support: ClearanceSupport::Point(at), diameter_nm: 3 };
        let items = [RoundSupport { diameter_nm: 0, ..value }, value];
        let original = Source { index: 0, bounds: [-8, 0, -4, 4] };
        let try_source = |s, id| check(&items, 1, &[s], &[id], CancellationToken::empty());
        try_source(original, 1).unwrap();
        for (s, id) in [
            (original, 0), (Source { index: 1, ..original }, 1),
            (Source { bounds: [-9, 0, -4, 4], ..original }, 1),
            (Source { bounds: [-6, 2, -4, 4], ..original }, 1),
        ] {
            assert_eq!(try_source(s, id).unwrap_err().code, ErrorCode::CandidateRejected);
        }
    }
}
