//! 只从已核验的有限最近集合取真点。没有由自由参数或格号拼装足点的入口。

use super::{coordinate::Compare, point, ClearanceFeet, ClearanceSupport};
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use core::{cmp::Ordering, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_region_boundary::{ClearanceFootKind, foot_coordinate::{self, Image, Source}};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_support_checker::DirectedFragment::{Arc, Segment};

/// 自持的单个有限足点，以已核对的原点、支撑和特征精确定义。
#[derive(Clone, Copy)]
pub struct ClearanceFoot {
    feet: ClearanceFeet,
    index: usize,
}

impl ClearanceFeet {
    /// 从零开始。双端并列时起点在前。整个支撑为最近集合时任意下标都返回 None。
    pub fn get(self, index: usize) -> Option<ClearanceFoot> {
        (index < self.finite_count()?).then_some(ClearanceFoot { feet: self, index })
    }
}

impl ClearanceFoot {
    /// 双端并列时，分别返回原起点和原终点的类别。
    pub fn kind(self) -> ClearanceFootKind {
        use ClearanceFootKind::*;
        match self.feet.kind() {
            BothEndpoints if self.index == 0 => Start,
            BothEndpoints => End,
            kind => kind,
        }
    }

    /// 比较真足点的两个坐标与两个整纳米值，不作量化。
    pub fn compare_nm(self, reference: [i64; 2]) -> Result<[Ordering; 2]> {
        self.compare_nm_with_cancel(reference, CancellationToken::empty())
    }

    /// @brief 对各轴取真实大小关系，精确相等返回 Equal。
    /// @post 任一轴错误或取消不交付。原图及集合释放后仍可调用。
    /// @complexity 固定规模，最多两次有界代数比较，调用内独占暂存。
    pub fn compare_nm_with_cancel(
        self, reference: [i64; 2], cancel: CancellationToken<'_>,
    ) -> Result<[Ordering; 2]> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let ledger = self.ledger(0, cancel)?;
        self.run(&ledger, cancel, || {}, |compare| point::compare_nm(compare, reference, cancel))
    }

    fn ledger(self, outer: u64, cancel: CancellationToken<'_>) -> Result<ResourceLedger> {
        // point.ledger 另计行程表达式、实根运算控制、字区所有权及两轴结果槽。
        let extra = size_of::<(
            [ClearanceFoot; 12], [Source; 10], [Image; 10], [ClearanceSupport; 6],
            [i128; 48], [usize; 128], [Error; 12], [CancellationToken<'_>; 12],
        )>() as u64;
        self.feet.source().ledger(outer.checked_add(extra).ok_or_else(capacity_error)?, cancel)
    }

    fn run<T>(
        self, ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
        op: impl FnOnce(&mut Compare<'_>) -> Result<T>,
    ) -> Result<T> {
        let candidate = self.evaluate(ledger, cancel, op);
        ledger.seal()?;
        let value = candidate?;
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        Ok(value)
    }

    fn evaluate<T>(
        self, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
        op: impl FnOnce(&mut Compare<'_>) -> Result<T>,
    ) -> Result<T> {
        use ClearanceFootKind::*;
        use ClearanceSupport as S;
        let fixed = |p: [i32; 2], axis: usize, h: i128| {
            require(axis < 2)?;
            Ok((2*i128::from(p[axis])).cmp(&h))
        };
        let image = match (self.feet.target(), self.kind()) {
            (S::Point(p), Point) => return op(&mut |i,h| fixed([p.x(),p.y()], i, h)),
            (S::Fragment(Segment { start, .. } | Arc { start, .. }), Start) => {
                return op(&mut |i,h| fixed(start, i, h));
            }
            (S::Fragment(Segment { end, .. } | Arc { end, .. }), End) => {
                return op(&mut |i,h| fixed(end, i, h));
            }
            (S::Fragment(Segment { start, end }), SegmentInterior) => Image::Project { start, end },
            (S::Fragment(Arc { center, start, .. }), Radial) => Image::Radial { center, through: start },
            (S::Circle { center, through }, Radial) => Image::Radial {
                center: [center.x(), center.y()], through: [through.x(), through.y()],
            },
            _ => return Err(rejected()),
        };
        let source = self.feet.source().expression().algebraic()?;
        let mut words = BudgetedScratch::try_allocate_filled(ledger, foot_coordinate::words()?, 0u32, cancel)
            .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
        op(&mut |i,h| foot_coordinate::compare(source, image, i, h, words.as_mut_slice(), cancel))
    }
}

/// @brief 将一个真实足点显式转换成两轴最近格号，保留正负半格的偶格规则。
/// @pre 正格距。outer 是调用侧尚未计入的控制对象字节数。
/// @post 逐轴复核格号及坐标可表示性，失败或取消不交付任何一轴。
/// @complexity 每轴至多 35 次比较，独占一份受控字区，常数空间。
pub fn clearance_foot_grid_indices(
    foot: ClearanceFoot, origin: [i64; 2], pitch: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<[i64; 2]> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    if pitch == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let ledger = foot.ledger(outer, cancel)?;
    foot.run(&ledger, cancel, || {}, |compare| point::grid_indices(compare, origin, pitch, cancel))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{ClearanceParameter, publish_segment_obstacle_map};
    use cosmos_foundation::CancellationState;
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;

    #[test]
    fn foot_coordinate_releases_scratch_on_budget_failure_and_commit_cancellation() {
        let p = Point::try_from_i32(RawPoint32::new(2,1)).unwrap();
        let map = publish_segment_obstacle_map([p; 2], &[], CancellationToken::empty(), 0).unwrap();
        let point = map.locate(ClearanceParameter::from_ratio(1, 2).unwrap()).unwrap().point();
        let target = ClearanceSupport::Fragment(Segment { start: [0,0], end: [5,5] });
        let foot = point.nearest_on(target).unwrap().get(0).unwrap();
        let state = CancellationState::new();
        let token = state.token();
        let ledger = foot.ledger(0, token).unwrap();
        let fixed = ledger.snapshot().exit;
        let borrowed = token.borrowed_state_bytes() as u64;
        let limit = fixed + borrowed;
        let limited = ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
        let err = foot.run(&limited, token, || panic!("不得提交"), |cmp| cmp(0,3)).unwrap_err();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        let err = foot.run(&ledger, token, || {
            assert_eq!(ledger.snapshot().state, LedgerState::Sealed);
            state.request_cancel();
        }, |cmp| {
            assert_eq!(cmp(0,3)?, Ordering::Equal);
            cmp(1,3)
        }).unwrap_err();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for snapshot in [limited.snapshot(), ledger.snapshot()] {
            assert_eq!(snapshot.state, LedgerState::Sealed);
            assert_eq!((snapshot.used, snapshot.pending), (snapshot.exit, 0));
        }
    }
}
