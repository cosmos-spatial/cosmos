//! 已定位行程点的自持表达式与显式平台网格转换。格号不参与后续精确几何。

use super::{coordinate::Compare, location::ClearanceLocation, point_source::PointSource};
use super::super::entry;
use crate::arc_profile;
use crate::error::{cancel_at, capacity_error, observe_at, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::{cmp::Ordering::{self, Equal, Greater, Less}, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{arc_profile::{CircleTraversal, CircularSource}, clearance_grid};
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::DirectedFragment;

/// 精确平面点，保留已验路径与参数。可脱离原图保存，不以表达式相同判定几何相等。
#[derive(Clone, Copy)]
pub struct ClearancePoint(PointSource);

impl ClearanceLocation<'_, [Point; 2]> {
    /// 取出直段上的真点，保留静止路径和精确行程参数。
    pub fn point(self) -> ClearancePoint {
        ClearancePoint::on_segment(self.map.source(), self.parameter)
    }
}

impl ClearanceLocation<'_, DirectedFragment> {
    /// 取出解析弧上的真点，图内坐标为半角正切。
    pub fn point(self) -> ClearancePoint {
        ClearancePoint::on_circular(CircularSource::Arc(self.map.source()), self.parameter)
    }
}

impl ClearanceLocation<'_, CircleTraversal> {
    /// 出发和返回的几何坐标相等，原图的两个时刻仍分别保留。
    pub fn point(self) -> ClearancePoint {
        ClearancePoint::on_circular(CircularSource::Traversal(self.map.source()), self.parameter)
    }
}

impl ClearancePoint {
    /// 分别比较 x 与 reference[0]、y 与 reference[1] 的真实大小，单位为纳米。
    pub fn compare_nm(self, reference: [i64; 2]) -> Result<[Ordering; 2]> {
        self.compare_nm_with_cancel(reference, CancellationToken::empty())
    }

    /// @brief 精确比较两个坐标与对应整纳米值，不对行程点取整。
    /// @post 各轴返回 Less、Equal 或 Greater。任一轴失败或取消不交付部分结果。
    /// @complexity 固定值域内每轴至多两次实根比较，调用独占受控字区。
    pub fn compare_nm_with_cancel(
        self, reference: [i64; 2], cancel: CancellationToken<'_>,
    ) -> Result<[Ordering; 2]> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let ledger = self.ledger(0, cancel)?;
        self.run(&ledger, cancel, || {}, |compare| compare_nm(compare, reference, cancel))
    }

    pub(super) fn controls(self, outer: u64) -> Result<u64> {
        let extra = size_of::<(
            [ClearancePoint; 12], [Result<[i64; 2]>; 10], [Result<[Ordering; 2]>; 8],
            [i128; 112], [i64; 40], [usize; 64], [Error; 16], [CancellationToken<'_>; 16],
        )>() as u64;
        let total = outer.checked_add(extra).ok_or_else(capacity_error)?;
        match self.0 {
            PointSource::Line(..) => entry::controls(total),
            PointSource::Circular(..) => arc_profile::controls(total),
        }
    }

    pub(super) fn expression(self) -> PointSource { self.0 }

    pub(in crate::segment_profile) fn on_circular(
        source: CircularSource, parameter: arc_profile::ArcClearanceParameter,
    ) -> Self {
        Self(PointSource::Circular(source, parameter))
    }

    pub(in crate::segment_profile) fn on_segment(
        source: [Point; 2], parameter: super::super::ClearanceParameter,
    ) -> Self {
        Self(PointSource::Line(source, parameter))
    }

    pub(in crate::segment_profile) fn ledger(self, outer: u64, cancel: CancellationToken<'_>) -> Result<ResourceLedger> {
        self.ledger_for(outer, 0, cancel)
    }

    pub(in crate::segment_profile) fn ledger_for(
        self, outer: u64, inputs: usize, cancel: CancellationToken<'_>,
    ) -> Result<ResourceLedger> {
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let bytes = inputs.checked_add(cancel.borrowed_state_bytes()).ok_or_else(capacity_error)?;
        let borrowed = u64::try_from(bytes).map_err(|_| capacity_error())?;
        ResourceLedger::new(borrowed, self.controls(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
    }

    fn run<T>(
        self, ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
        operation: impl FnOnce(&mut Compare<'_>) -> Result<T>,
    ) -> Result<T> {
        let result = self.0.evaluate(ledger, cancel, operation);
        ledger.seal()?;
        let value = result?;
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        Ok(value)
    }
}

/// @brief 仅转换单个已签发点。每轴取最近格号，正负半格均归偶号。
/// @pre pitch 为正整纳米，outer 计入当前 SDK 外层控制。
/// @post 先检查候选的两个半格界，再检查 i64 格号和实际坐标。任一轴失败均不交付。
/// @complexity 每轴最多 33 次二分和两次半格核验。同步调用独占一次数值区。
pub fn clearance_grid_indices(
    point: ClearancePoint, origin: [i64; 2], pitch: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<[i64; 2]> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    if pitch == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let ledger = point.ledger(outer, cancel)?;
    point.run(&ledger, cancel, || {}, |compare| grid_indices(compare, origin, pitch, cancel))
}

pub(super) fn compare_nm(
    compare: &mut Compare<'_>, reference: [i64; 2], cancel: CancellationToken<'_>,
) -> Result<[Ordering; 2]> {
    let stage = ErrorStage::CandidateValidation;
    let mut axis = |i: usize| {
        observe_at(cancel, stage)?;
        compare(i, 2*i128::from(reference[i])).map_err(cancel_at(stage))
    };
    Ok([axis(0)?, axis(1)?])
}

/// 共用两轴候选生成和独立半格复核。调用者分别提供行程点或足点的真实坐标谓词。
pub(super) fn grid_indices(
    compare: &mut Compare<'_>, origin: [i64; 2], pitch: u32, cancel: CancellationToken<'_>,
) -> Result<[i64; 2]> {
    let mut axis = |i: usize| {
        let stage = ErrorStage::CandidateConstruction;
        observe_at(cancel, stage)?;
        let candidate = clearance_grid::nearest(origin[i], pitch, |h| compare(i, h), cancel)
            .map_err(cancel_at(stage))?;
        let stage = ErrorStage::CandidateValidation;
        observe_at(cancel, stage)?;
        verify_index(candidate, origin[i], pitch, |h| compare(i, h)).map_err(cancel_at(stage))
    };
    Ok([axis(0)?, axis(1)?])
}

/// 在无限格上独立检查单元归属。错误候选不得伪装成输出不可表示。
fn verify_index(
    k: i128, origin: i64, pitch: u32, mut compare: impl FnMut(i128) -> Result<Ordering>,
) -> Result<i64> {
    require(pitch > 0 && k.unsigned_abs() < (1u128 << 64))?;
    let step = i128::from(pitch);
    let center = i128::from(origin) + k * step;
    let left = compare(2*center - step)?;
    let right = compare(2*center + step)?;
    let even = k % 2 == 0;
    require(left == Greater || even && left == Equal)?;
    require(right == Less || even && right == Equal)?;
    let error = |_| Error::new(ErrorCode::CoordinateOutOfRange);
    i64::try_from(center).map_err(error)?;
    i64::try_from(k).map_err(error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::CancellationState;
    use cosmos_pointset_checker::RawPoint32;
    use cosmos_runtime::LedgerState;

    #[test]
    fn arbitrary_grid_claims_are_checked_before_conversion_to_i64() {
        let sign = |h: i128| Ok(3i128.cmp(&h));
        assert_eq!(verify_index(2, 0, 1, sign).unwrap(), 2);
        for k in [1, 3, i128::MIN, i128::MAX] {
            assert_eq!(verify_index(k, 0, 1, sign).unwrap_err().code, ErrorCode::CandidateRejected);
        }
        let zero = |h: i128| Ok(0i128.cmp(&h));
        let beyond = 1i128 << 63;
        assert_eq!(verify_index(beyond, i64::MIN, 1, zero).unwrap_err().code, ErrorCode::CoordinateOutOfRange);
        assert_eq!(verify_index(beyond + 1, i64::MIN, 1, zero).unwrap_err().code, ErrorCode::CandidateRejected);
    }

    #[test]
    fn failing_or_cancelled_comparison_returns_no_value_and_seals_after_release() {
        let p = Point::try_from_i32(RawPoint32::new(0, 0)).unwrap();
        let t = crate::segment_profile::ClearanceParameter::from_ratio(1, 2).unwrap();
        let point = ClearancePoint(PointSource::Line([p; 2], t));
        let token = CancellationState::new();
        let borrowed = token.token().borrowed_state_bytes() as u64;
        let fixed = point.controls(0).unwrap();
        let limit = fixed + borrowed;
        let limited = ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
        let err = point.run(&limited, token.token(), || panic!("不得提交"), |compare| compare(0, 0)).unwrap_err();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        let ledger = point.ledger(0, token.token()).unwrap();
        let err = point.run(&ledger, token.token(), || {
            assert_eq!(ledger.snapshot().state, LedgerState::Sealed);
            token.request_cancel();
        }, |compare| compare(0, 0)).unwrap_err();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for book in [limited.snapshot(), ledger.snapshot()] {
            assert_eq!(book.state, LedgerState::Sealed);
            assert_eq!((book.used, book.pending), (book.exit, 0));
        }
    }
}
