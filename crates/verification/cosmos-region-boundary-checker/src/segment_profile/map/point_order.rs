//! 跨路径比较两个已验位置。两侧都从原来的几何和真参数恢复。

use super::{ClearancePoint, workspace};
use crate::error::{cancel_at, observe_at};
use core::{cmp::Ordering, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::foot_coordinate::{self, Source};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

impl ClearancePoint {
    /// 比较两个独立的精确行程点到同一个参考点的欧氏距离。Less 表示当前点更近。
    pub fn compare_distance_to(self, other: Self, reference: Point) -> Result<Ordering> {
        self.compare_distance_to_with_cancel(other, reference, CancellationToken::empty())
    }

    /// @brief 在原参数实值上比较，停驻、不同路径经过同一点或等距异点均允许。
    /// @post 不将点投到制造网格。取消或预算不足不交付次序，也不修改这两个点。
    /// @complexity 固定域内常数次实根运算。自持点按值传入，工作区限于本次同步调用。
    pub fn compare_distance_to_with_cancel(
        self, other: Self, reference: Point, cancel: CancellationToken<'_>,
    ) -> Result<Ordering> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let ledger = self.ledger(other.controls(controls())?, cancel)?;
        run([self, other], reference, &ledger, cancel, || {})
    }
}

fn run(
    pair: [ClearancePoint; 2], reference: Point, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<Ordering> {
    let result = compare(pair, reference, &mut None, ledger, cancel);
    ledger.seal()?;
    let order = result?;
    before_commit();
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(order)
}

/// 两侧原图恢复与数值控制分别由上层计入。这里补齐跨点表达式和交叉比较的活跃值。
pub(in crate::segment_profile) fn controls() -> u64 {
    size_of::<(
        [ClearancePoint; 12], [Point; 8], [Result<Source>; 16], [i128; 96], [usize; 128],
        [Result<BudgetedScratch<'_, u32>>; 4], [CancellationToken<'_>; 12],
        [Result<Ordering>; 8], [Error; 16],
    )>() as u64
}

/// 调用方独占同一字区。只复用存储，不复用根基、掩码或上一次比较的结果。
pub(in crate::segment_profile) fn compare<'l>(
    [left, right]: [ClearancePoint; 2], reference: Point,
    owner: &mut Option<BudgetedScratch<'l, u32>>, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    observe_at(cancel, ErrorStage::CandidateValidation)?;
    let sources = [left.expression().algebraic()?, right.expression().algebraic()?];
    foot_coordinate::compare_point_order(sources, reference, || {
        workspace(owner, foot_coordinate::point_order_words, ledger, cancel)
    }, cancel).map_err(cancel_at(ErrorStage::CandidateValidation))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arc_profile::ArcClearanceParameter;
    use crate::segment_profile::{CircleTraversal, ClearanceParameter};
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_intersection::ArcDirection;
    use cosmos_pointset_checker::RawPoint32;
    use cosmos_region_boundary::arc_profile::CircularSource;
    use cosmos_runtime::LedgerState;

    fn pair(d: u64) -> [ClearancePoint; 2] {
        let p = Point::try_from_i32(RawPoint32::new(3, 4)).unwrap();
        let circle = CircleTraversal {
            center: Point::default(), start: p, direction: ArcDirection::Clockwise,
        };
        [
            ClearancePoint::on_segment([p; 2], ClearanceParameter::from_ratio(0, 1).unwrap()),
            ClearancePoint::on_circular(CircularSource::Traversal(circle),
                ArcClearanceParameter::from_chart_ratio(0, d-1, d).unwrap()),
        ]
    }

    #[test]
    fn fixed_needs_no_buffer_and_overflow_reuses_only_storage() {
        let cancel = CancellationToken::empty();
        let [a, b] = pair(u64::MAX);
        let ledger = a.ledger(b.controls(controls()).unwrap(), cancel).unwrap();
        let mut owner = None;
        let o = Point::default();
        assert_eq!(compare(pair(3), o, &mut owner, &ledger, cancel).unwrap(), Ordering::Equal);
        assert!(owner.is_none());
        assert_eq!(compare([a, b], o, &mut owner, &ledger, cancel).unwrap(), Ordering::Equal);
        let first = owner.as_mut().unwrap().as_mut_slice().as_ptr();
        let origin = Point::try_from_i32(RawPoint32::new(3, 4)).unwrap();
        assert_eq!(compare([b, a], origin, &mut owner, &ledger, cancel).unwrap(), Ordering::Greater);
        assert_eq!(owner.as_mut().unwrap().as_mut_slice().as_ptr(), first);
        let state = CancellationState::new();
        state.request_cancel();
        let e = compare([a, b], o, &mut owner, &ledger, state.token()).unwrap_err();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::CandidateValidation)));
        drop(owner);
        ledger.seal().unwrap();
    }

    #[test]
    fn no_result_on_exhaustion_or_cancellation() {
        let state = CancellationState::new();
        let [a, b] = pair(u64::MAX);
        let o = Point::default();
        let ledger = a.ledger(b.controls(controls()).unwrap(), state.token()).unwrap();
        let s = ledger.snapshot();
        assert_eq!(s.borrowed, state.token().borrowed_state_bytes() as u64);
        let limited = ResourceLedger::new(s.borrowed, s.exit, s.high_water, s.high_water).unwrap();
        let e = run([a, b], o, &limited, state.token(), || panic!("预算不足")).unwrap_err();
        assert_eq!(e.code, ErrorCode::BudgetExceeded);
        let e = run([a, b], o, &ledger, state.token(), || state.request_cancel()).unwrap_err();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        let e = b.compare_distance_to_with_cancel(a, o, state.token()).unwrap_err();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
        for l in [limited, ledger] {
            let s = l.snapshot();
            assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
        }
    }
}
