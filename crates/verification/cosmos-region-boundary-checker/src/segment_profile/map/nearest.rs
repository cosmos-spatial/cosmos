//! 单个真点到一组闭目标的全部最小来源。原号始终相对于本次切片。

use super::{ClearanceFeet, ClearancePoint, ClearanceSupport, distance::{self, Distance}, nearest_check};
use crate::error::{cancel_at, capacity_error, observe_at, rejected};
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer, SharedBuffer};
use cosmos_region_boundary::{clearance_feet, clearance_nearest::{self, decode}};
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost,
};

/// 一个真点到非空切片的全部最近来源。借用原目标，冻结表按原号递增。
pub struct NearestSupports<'a> {
    source: ClearancePoint,
    targets: &'a [ClearanceSupport],
    words: SharedBuffer<u64>,
}

impl NearestSupports<'_> {
    /// 达到最短距离的来源数。一个来源可能有两个或无穷多个最近足点。
    pub fn len(&self) -> usize { self.words.len() }
    pub fn is_empty(&self) -> bool { self.words.is_empty() }

    /// 按结果序号取原输入下标和完整足点集，越界返回 None。单项可脱离原输入使用。
    pub fn get(&self, index: usize) -> Option<(u32, ClearanceFeet)> {
        let (id, kind) = decode(*self.words.as_slice().get(index)?)?;
        let target = *self.targets.get(id as usize)?;
        Some((id, ClearanceFeet::from_verified(self.source, target, kind)))
    }

    /// 按原输入次序遍历，不去重，不分配。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (u32, ClearanceFeet)> + '_ {
        (0..self.len()).map(|i| self.get(i).expect("冻结下标与足点类别已逐项核对"))
    }
}

impl ClearancePoint {
    /// 列出所有与本点距离最短的原目标和各自的全部最近足点。空批返回 None。
    pub fn nearest_among(self, targets: &[ClearanceSupport]) -> Result<Option<NearestSupports<'_>>> {
        self.nearest_among_with_cancel(targets, CancellationToken::empty())
    }

    /// @brief 在同一真点按原距离比较，忽略其他查询中的阈值和分组。
    /// @pre 同坐标系，输入数适合 u32。结果存续期间借用此次不可变切片。
    /// @post 非空批至少一个最近来源，重复出现各自保留。非法目标报原序号，失败无部分值。
    /// @complexity N 个目标，至多 2(N−1) 次距离比较。临时 N 个 u64 和固定数值区，
    /// 冻结载荷每个并列来源一个 u64。同步执行，不共享暂存。
    pub fn nearest_among_with_cancel<'a>(
        self, targets: &'a [ClearanceSupport], cancel: CancellationToken<'_>,
    ) -> Result<Option<NearestSupports<'a>>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let count = u32::try_from(targets.len()).map_err(|_| capacity_error())?;
        let ledger = self.ledger_for(controls()?, size_of_val(targets), cancel)?;
        publish(self, targets, count, &ledger, cancel, || {})
    }
}

fn publish<'a>(
    point: ClearancePoint, targets: &'a [ClearanceSupport], count: u32, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<Option<NearestSupports<'a>>> {
    if targets.is_empty() {
        ledger.seal()?;
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        return Ok(None);
    }
    let result = prepare(point, targets, count, ledger, cancel).and_then(|prepared| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = prepared.finish_for_return().map_err(|(error, _)| error)?;
        Ok(Some(NearestSupports { source: point, targets, words }))
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    point: ClearancePoint, targets: &[ClearanceSupport], count: u32,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u64>> {
    let frozen = verified(point, targets, count, ledger, cancel)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    frozen.try_prepare_shared().map_err(|(error, _)| error)
}

/// 按本次原序验证全部最近来源及其足点类别，冻结载荷仍由当前调用的账目持有。
/// 调用者继续用同一份只读目标解释原号，不得将别的目标表与这些类别配对。
pub(in crate::segment_profile) fn verified<'l>(
    point: ClearancePoint, targets: &[ClearanceSupport], count: u32,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    crate::error::require(count as usize == targets.len() && count > 0)?;
    for (i, target) in targets.iter().enumerate() {
        observe_at(cancel, ErrorStage::InputValidation)?;
        target.validate().map_err(|error| Error { input_index: Some(i as u64), ..error })?;
    }
    point.expression().project(ledger, cancel, |sign| {
        let mut distance = Distance::new(point, ledger, cancel)?;
        let at = |index: u32| targets.get(index as usize).copied().ok_or_else(rejected);
        let stage = ErrorStage::CandidateConstruction;
        observe_at(cancel, stage)?;
        let candidate = clearance_nearest::build(
            count,
            |i| clearance_feet::select(at(i)?, &mut *sign),
            |(i,a), (j,b)| distance.order((at(i)?,a), (at(j)?,b)),
            ledger, cancel,
        ).map_err(cancel_at(stage))?;
        nearest_check::verify(
            targets, candidate.as_slice(), sign, |a,b| distance.order(a,b), cancel,
        ).map_err(cancel_at(ErrorStage::CandidateValidation))?;
        Ok(candidate)
    })
}

pub(in crate::segment_profile) fn controls() -> Result<u64> {
    let local = size_of::<(
        [Result<Option<NearestSupports<'_>>>; 8], [Result<BudgetedScratch<'_, u64>>; 4],
        [BufferLayout<u64>; 4], [LoanBuffer<'_, u64>; 4],
        [Result<BudgetedBuffer<'_, u64, Building>>; 4], [Result<BudgetedBuffer<'_, u64, Frozen>>; 5],
        [Result<PreparedResult<'_, u64>>; 5], [ClearanceSupport; 20], [Error; 24],
        [usize; 144], [i128; 48], [u64; 60], [CancellationToken<'_>; 24],
    )>() as u64;
    [distance::controls(), local, resource_entry_control_cost::<u32>()?,
        resource_entry_control_cost::<u64>()?, resource_entry_control_cost::<u64>()?,
        shared_result_control_cost::<u64>()?].into_iter()
        .try_fold(0, |sum, bytes| u64::checked_add(sum, bytes).ok_or_else(capacity_error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{ClearanceParameter, publish_segment_obstacle_map};
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;

    fn point(x: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, 0)).unwrap() }

    fn inputs() -> (ClearancePoint, [ClearanceSupport; 3]) {
        let map = publish_segment_obstacle_map([point(0); 2], &[], CancellationToken::empty(), 0).unwrap();
        let source = map.locate(ClearanceParameter::from_ratio(0,1).unwrap()).unwrap().point();
        (source, [1,2,-1].map(|x| ClearanceSupport::Point(point(x))))
    }

    #[test]
    fn missing_ties_bad_references_and_wrong_feature_codes_are_rejected() {
        let (point, targets) = inputs();
        let cancel = CancellationToken::empty();
        let ledger = point.ledger_for(controls().unwrap(), size_of_val(&targets), cancel).unwrap();
        point.expression().project(&ledger, cancel, |sign| {
            let mut distance = Distance::new(point, &ledger, cancel)?;
            let mut check = |words: &[u64]| nearest_check::verify(
                &targets, words, sign, |a,b| distance.order(a,b), cancel,
            );
            // 点类别码为 0。两个等距来源 0、2 必须各出现一次。
            check(&[0,2]).unwrap();
            for bad in [
                &[][..], &[0], &[2], &[1], &[0,1,2], &[0,2,2], &[2,0],
                &[0,3], &[3], &[0,(1<<32)|2], &[0,u64::MAX], &[0,0],
            ] {
                assert_eq!(check(bad).unwrap_err().code, ErrorCode::CandidateRejected);
            }
            Ok(())
        }).unwrap();
        ledger.seal().unwrap();
    }

    #[test]
    fn nested_comparison_and_prepared_publication_leave_no_budget_on_failure() {
        use crate::segment_profile::ClearanceObstacle;
        let (_, targets) = inputs();
        let xy = |x,y| Point::try_from_i32(RawPoint32::new(x,y)).unwrap();
        let support = ClearanceSupport::Circle { center: xy(0,0), through: xy(1,1) };
        let map = publish_segment_obstacle_map(
            [xy(0,1),xy(4,1)], &[ClearanceObstacle { support, threshold_nm: 1 }], CancellationToken::empty(), 0,
        ).unwrap();
        // 实际四次位置必须走通用路径。普通整数位置在下一个测试中用相同小预算成功。
        let point = map.locate(map.get(1).unwrap().parameter()).unwrap().point();
        let state = CancellationState::new();
        let token = state.token();
        let ledger = point.ledger_for(controls().unwrap(), size_of_val(&targets), token).unwrap();
        let borrowed = (size_of_val(&targets) + token.borrowed_state_bytes()) as u64;
        let snapshot = ledger.snapshot();
        assert_eq!(snapshot.borrowed, borrowed);
        // 留足方向判号与候选前缀，压低上限使首次距离字区申请失败。
        let limit = borrowed + snapshot.exit + 512 * 1024;
        let limited = ResourceLedger::new(borrowed, snapshot.exit, limit, limit).unwrap();
        let err = publish(point, &targets, 3, &limited, token, || panic!("不得提交")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        assert!(limited.snapshot().high_water > snapshot.exit + borrowed);
        let err = publish(point, &targets, 3, &ledger, token, || state.request_cancel()).err().unwrap();
        assert_eq!((err.code,err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for book in [limited.snapshot(), ledger.snapshot()] {
            assert_eq!(book.state, LedgerState::Sealed);
            assert_eq!((book.used, book.pending), (book.exit, 0));
        }
    }

    #[test]
    fn integer_batches_keep_all_ties_without_the_radical_distance_table() {
        use cosmos_intersection::ArcDirection::Counterclockwise;
        use cosmos_support_checker::DirectedFragment::{Arc, Segment};
        let (source, _) = inputs();
        let cancel = CancellationToken::empty();
        let mut limited_ok = [false; 2];
        for (case, mixed) in [false,true].into_iter().enumerate() {
            let targets: [_; 256] = core::array::from_fn(|i| {
                let x = 2 + (i%255) as i32;
                if !mixed || i == 255 { return ClearanceSupport::Point(point(x)); }
                match i%4 {
                    0 => ClearanceSupport::Point(point(x)),
                    1 => ClearanceSupport::Fragment(Segment { start: [x,-1], end: [x,1] }),
                    2 => ClearanceSupport::Circle { center: point(x+1), through: point(x) },
                    _ => ClearanceSupport::Fragment(Arc {
                        start: [x+1,1], end: [x+1,-1], center: [x+1,0], direction: Counterclockwise,
                    }),
                }
            });
            let ledger = source.ledger_for(controls().unwrap(), size_of_val(&targets), cancel).unwrap();
            let answer = publish(source, &targets, 256, &ledger, cancel, || {}).unwrap().unwrap();
            assert!(answer.iter().map(|(id,_)| id).eq([0,255]));
            let book = ledger.snapshot();
            drop(answer);
            let limit = book.borrowed + book.exit + 512*1024;
            let limited = ResourceLedger::new(book.borrowed,book.exit,limit,limit).unwrap();
            let result = publish(source, &targets, 256, &limited, cancel, || {});
            match result {
                Ok(Some(values)) => limited_ok[case] = values.iter().map(|(id,_)| id).eq([0,255]),
                Err(error) => assert_eq!(error.code, ErrorCode::BudgetExceeded),
                Ok(None) => panic!("非空来源应有最小值"),
            }
        }
        assert_eq!(limited_ok,[true,true]);
    }
}
