//! 封装已经核过的全部最近足点。保留原方向和真值表达式，连续族没有任意代表点。

use super::{feet_check, point::ClearancePoint, result::ClearanceSupport};
use crate::error::{cancel_at, observe_at};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_region_boundary::{ClearanceFootKind, clearance_feet};
use cosmos_runtime::ResourceLedger;

/// 一个行程点到单个闭目标的全部最近足点。保留自持表达式，可脱离原图使用。
///
/// 设源点为 P，直段 A 到 B 的方向 D=B−A，段内足点为 A+D((P−A)·D)/(D·D)。
/// 设圆心为 C，半径平方为 r，径向足点为 C+√(r/|P−C|²)(P−C)。
/// 圆心情形直接取整个原支撑，此时不使用径向公式。
#[derive(Clone, Copy)]
pub struct ClearanceFeet {
    source: ClearancePoint,
    target: ClearanceSupport,
    kind: ClearanceFootKind,
}

impl ClearanceFeet {
    /// 只用于解码已对照同一位置和目标逐项核销的冻结最近表。
    pub(super) fn from_verified(
        source: ClearancePoint, target: ClearanceSupport, kind: ClearanceFootKind,
    ) -> Self {
        Self { source, target, kind }
    }

    /// 点支撑只有一个足点。仅供已核对位置的点目标查询封装结果。
    pub(in crate::segment_profile) fn fixed_point(
        source: ClearancePoint, reference: cosmos_pointset_checker::Point,
    ) -> Self {
        Self { source, target: ClearanceSupport::Point(reference), kind: ClearanceFootKind::Point }
    }

    /// 原行程点。
    pub fn source(self) -> ClearancePoint { self.source }

    /// 原目标。整族情形即为所有最近足点的完整支撑。
    pub fn target(self) -> ClearanceSupport { self.target }

    /// 类别保留原始起止身份和全部并列。
    pub fn kind(self) -> ClearanceFootKind { self.kind }

    /// 有限时返回不同足点数，整条弧或整圆返回 None。
    pub fn finite_count(self) -> Option<usize> {
        match self.kind {
            ClearanceFootKind::WholeSupport => None,
            ClearanceFootKind::BothEndpoints => Some(2),
            _ => Some(1),
        }
    }
}

impl ClearancePoint {
    /// 返回到同一坐标系中单个闭目标的全部最近足点。
    pub fn nearest_on(self, target: ClearanceSupport) -> Result<ClearanceFeet> {
        self.nearest_on_with_cancel(target, CancellationToken::empty())
    }

    /// @brief 在原始精确位置求全部最近足点，独立核对后按值交付。
    /// @pre 单个合法支撑。整圆仅指圆周。取消状态在同步调用内有效。
    /// @post 端点垂足归原端，双端并列和圆心整族均完整保留。失败或取消不交付。
    /// @complexity 固定次数精确比较，复用一次独占受控暂存，时间和空间均有常数界。
    pub fn nearest_on_with_cancel(
        self, target: ClearanceSupport, cancel: CancellationToken<'_>,
    ) -> Result<ClearanceFeet> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        target.validate()?;
        let ledger = self.ledger(controls(), cancel)?;
        publish(self, target, &ledger, cancel, || {})
    }
}

// 查询、候选、复核及按值返回槽。原位置与实根比较的控制由 point.ledger 另计。
pub(in crate::segment_profile) fn controls() -> u64 {
    size_of::<(
        [Result<ClearanceFeet>; 8], [ClearancePoint; 6], [ClearanceSupport; 12],
        [i128; 24], [i64; 48], [usize; 48], [Error; 12], [CancellationToken<'_>; 8],
    )>() as u64
}

fn publish(
    source: ClearancePoint, target: ClearanceSupport, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<ClearanceFeet> {
    let candidate = checked(source, target, ledger, cancel);
    ledger.seal()?;
    let value = candidate?;
    before_commit();
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(value)
}

/// 同一上层查询已校验输入并负责封账和提交。仅在该账内临时借用方向字区。
pub(in crate::segment_profile) fn checked(
    source: ClearancePoint, target: ClearanceSupport, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<ClearanceFeet> {
    source.expression().project(ledger, cancel, |sign| {
        let kind = verified_kind(target, sign, cancel)?;
        Ok(ClearanceFeet { source, target, kind })
    })
}

/// 判号函数由检查侧绑定在同一源点上，生产分类不能自行签发。
pub(in crate::segment_profile) fn verified_kind(
    target: ClearanceSupport,
    sign: &mut dyn FnMut([i32; 2], [i64; 2]) -> Result<core::cmp::Ordering>,
    cancel: CancellationToken<'_>,
) -> Result<ClearanceFootKind> {
    let stage = ErrorStage::CandidateConstruction;
    observe_at(cancel, stage)?;
    let kind = clearance_feet::select(target, &mut *sign).map_err(cancel_at(stage))?;
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel, stage)?;
    feet_check::verify(target, kind, sign).map_err(cancel_at(stage))?;
    Ok(kind)
}

/// 位置来自已验圆图。以真实参数上的方向谓词核对非零同向，再交给足点分类。
pub(in crate::segment_profile) fn on_ray(
    source: ClearancePoint, target: ClearanceSupport, center: [i32; 2], v: [i64; 2],
    words: &mut [u32], cancel: CancellationToken<'_>,
) -> Result<ClearanceFootKind> {
    use crate::error::require;
    use core::cmp::Ordering::{Equal, Greater};
    source.expression().project_in(words,cancel,|sign| {
        require(sign(center,v)? == Greater && sign(center,[-v[1],v[0]])? == Equal)?;
        verified_kind(target,sign,cancel)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{ClearanceParameter, publish_segment_obstacle_map};
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_intersection::ArcDirection;
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;
    use cosmos_support_checker::DirectedFragment;

    fn fixed(y: i32) -> ClearancePoint {
        let p = Point::try_from_i32(RawPoint32::new(0, y)).unwrap();
        let map = publish_segment_obstacle_map([p; 2], &[], CancellationToken::empty(), 0).unwrap();
        map.locate(ClearanceParameter::from_ratio(1, 2).unwrap()).unwrap().point()
    }

    fn upper() -> ClearanceSupport {
        ClearanceSupport::Fragment(DirectedFragment::Arc {
            start: [5,0], end: [-5,0], center: [0,0], direction: ArcDirection::Counterclockwise,
        })
    }

    #[test]
    fn a_partial_tie_or_spurious_radial_claim_cannot_pass() {
        use ClearanceFootKind::*;
        let token = CancellationToken::empty();
        for (y, expected) in [(-1, BothEndpoints), (0, WholeSupport), (1, Radial)] {
            let point = fixed(y);
            let ledger = point.ledger(controls(), token).unwrap();
            point.expression().project(&ledger, token, |sign| {
                for kind in [Start, End, SegmentInterior, Radial, BothEndpoints, WholeSupport, Point] {
                    let result = feet_check::verify(upper(), kind, sign);
                    if kind == expected { result.unwrap(); }
                    else { assert_eq!(result.unwrap_err().code, ErrorCode::CandidateRejected); }
                }
                for result in [sign([0,0], [i64::MIN,1]), sign([i32::MAX,0], [0,0])] {
                    assert_eq!(result.unwrap_err().code, ErrorCode::CandidateRejected);
                }
                Ok(())
            }).unwrap();
            ledger.seal().unwrap();
        }
    }

    #[test]
    fn budget_failure_and_commit_cancellation_return_no_foot_and_release_scratch() {
        let point = fixed(-1);
        let state = CancellationState::new();
        let token = state.token();
        let ledger = point.ledger(controls(), token).unwrap();
        let snapshot = ledger.snapshot();
        let borrowed = token.borrowed_state_bytes() as u64;
        let limit = borrowed + snapshot.exit;
        let limited = ResourceLedger::new(borrowed, snapshot.exit, limit, limit).unwrap();
        let err = publish(point, upper(), &limited, token, || panic!("不得提交")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        let err = publish(point, upper(), &ledger, token, || {
            assert_eq!(ledger.snapshot().state, LedgerState::Sealed);
            state.request_cancel();
        }).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for book in [limited.snapshot(), ledger.snapshot()] {
            assert_eq!(book.state, LedgerState::Sealed);
            assert_eq!((book.used, book.pending), (book.exit, 0));
        }
    }
}
