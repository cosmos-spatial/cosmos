//! 一个精确圆心与一批异宽目标的闭材料净距命中，原号相对于借用的本次切片。

use super::{ClearanceFeet, ClearancePoint, ClearanceSupport, distance, feet, round_table};
use crate::error::{cancel_at, capacity_error, observe_at, require};
use core::{cmp::Ordering, mem::{size_of, size_of_val}};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer, SharedBuffer};
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost,
};

/// 将闭支撑按给定直径加宽，并指定本条规则的整纳米下限。整圆按圆周加宽。
#[derive(Clone, Copy)]
pub struct RoundClearanceTarget {
    pub support: ClearanceSupport,
    pub diameter_nm: u32,
    pub threshold_nm: u64,
}

/// 按原号递增的全部低于下限或恰好等于下限的目标。源点自持，原目标不可变借用。
pub struct RoundClearanceHits<'a> {
    source: ClearancePoint,
    diameter_nm: u32,
    targets: &'a [RoundClearanceTarget],
    words: SharedBuffer<u64>,
}

impl<'a> RoundClearanceHits<'a> {
    pub fn source(&self) -> ClearancePoint { self.source }
    pub fn source_diameter_nm(&self) -> u32 { self.diameter_nm }
    pub fn targets(&self) -> &'a [RoundClearanceTarget] { self.targets }
    pub fn len(&self) -> usize { self.words.len() }
    pub fn is_empty(&self) -> bool { self.words.is_empty() }

    /// 按命中序号取原号、净距次序及中心支撑上全部最近足点。越界返回 None。
    /// 足点可以单独保存，不能当作材料交点。
    pub fn get(&self, index: usize) -> Option<(u32, Ordering, ClearanceFeet)> {
        let (id, order, kind) = round_table::decode(*self.words.as_slice().get(index)?)?;
        let support = self.targets.get(id as usize)?.support;
        Some((id, order, ClearanceFeet::from_verified(self.source, support, kind)))
    }

    /// 按原序遍历，重复输入各自保留。O(K) 时间，无新增分配。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (u32, Ordering, ClearanceFeet)> + '_ {
        (0..self.len()).map(|i| self.get(i).expect("命中及原始足点类别已逐项核对"))
    }
}

impl ClearancePoint {
    /// 检查以本点为圆心的圆盘，取全部小于或等于各自下限的目标。
    pub fn round_clearance_hits(
        self, source_diameter_nm: u32, targets: &[RoundClearanceTarget],
    ) -> Result<RoundClearanceHits<'_>> {
        self.round_clearance_hits_with_cancel(source_diameter_nm, targets, CancellationToken::empty())
    }

    /// @brief 源与目标直径均以整纳米输入，精确保留半纳米半径。零下限下接触和交叠都为等于。
    /// @pre 同坐标系，目标数适合 u32。支撑都须合法，包括任一侧零直径的情形。
    /// @post 零直径材料不命中，非法目标报原号。错误或取消不交付部分结果。
    /// @complexity M 个目标 O(M) 次定域运算，暂存 M 个字节和固定数值区，冻结 K 个 u64。
    /// @thread_safety 同步只读。方向和距离字区调用内独占，结果存续期间借用目标。
    pub fn round_clearance_hits_with_cancel<'a>(
        self, source_diameter_nm: u32, targets: &'a [RoundClearanceTarget], cancel: CancellationToken<'_>,
    ) -> Result<RoundClearanceHits<'a>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        u32::try_from(targets.len()).map_err(|_| capacity_error())?;
        let ledger = self.ledger_for(controls()?, size_of_val(targets), cancel)?;
        publish(self, source_diameter_nm, targets, &ledger, cancel, || {})
    }
}

fn controls() -> Result<u64> {
    // 方向字区的申请控制由原行程点计入。距离与逐项标记、冻结表共用本账目。
    let local = size_of::<(
        [Result<RoundClearanceHits<'_>>; 8], [Result<BudgetedScratch<'_, u8>>; 5],
        [BufferLayout<u64>; 4], [LoanBuffer<'_, u64>; 4],
        [Result<BudgetedBuffer<'_, u64, Building>>; 4], [Result<BudgetedBuffer<'_, u64, Frozen>>; 5],
        [Result<PreparedResult<'_, u64>>; 6], [RoundClearanceTarget; 14], [ClearancePoint; 10],
        [Error; 24], [CancellationToken<'_>; 24], [usize; 128], [u64; 64], [u32; 24],
    )>() as u64;
    [local, feet::controls(), distance::controls(), resource_entry_control_cost::<u32>()?,
        resource_entry_control_cost::<u8>()?, resource_entry_control_cost::<u64>()?,
        shared_result_control_cost::<u64>()?].into_iter()
        .try_fold(0, |n, bytes| u64::checked_add(n, bytes).ok_or_else(capacity_error))
}

fn publish<'a>(
    source: ClearancePoint, diameter_nm: u32, targets: &'a [RoundClearanceTarget],
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RoundClearanceHits<'a>> {
    let result = prepare(source, diameter_nm, targets, ledger, cancel).and_then(|prepared| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = prepared.finish_for_return().map_err(|(e, _)| e)?;
        Ok(RoundClearanceHits { source, diameter_nm, targets, words })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    source: ClearancePoint, diameter: u32, targets: &[RoundClearanceTarget],
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u64>> {
    let mut active = false;
    for (i, target) in targets.iter().enumerate() {
        observe_at(cancel, ErrorStage::InputValidation)?;
        target.support.validate().map_err(|e| Error { input_index: Some(i as u64), ..e })?;
        active |= diameter != 0 && target.diameter_nm != 0;
    }
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    // 任一侧全空时，校验过全部输入即可直接确认没有命中。
    let frozen = if active {
        let mut marks = BudgetedScratch::try_allocate(ledger, targets.len())?;
        let count = classify(source, diameter, targets, &mut marks, ledger, cancel)?;
        require(marks.as_slice().len() == targets.len())?;
        round_table::freeze(marks.as_slice(), count, ledger, cancel)?
    } else {
        round_table::freeze(&[], 0, ledger, cancel)?
    };
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    frozen.try_prepare_shared().map_err(|(e, _)| e)
}

/// 每个原号恰有一个检查侧记录。距离判号只作用于已在同一位置核实的足点类别。
fn classify(
    source: ClearancePoint, diameter: u32, targets: &[RoundClearanceTarget],
    marks: &mut BudgetedScratch<'_, u8>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<usize> {
    source.expression().project(ledger, cancel, |sign| {
        let mut work = distance::Distance::new(source, ledger, cancel)?;
        let stage = ErrorStage::CandidateValidation;
        let mut count = 0usize;
        for (i, t) in targets.iter().enumerate() {
            observe_at(cancel, stage)?;
            let hit = if t.diameter_nm == 0 {
                None
            } else {
                let kind = feet::verified_kind(t.support, sign, cancel)?;
                let order = work.round((t.support, kind), diameter, t.diameter_nm, t.threshold_nm)
                    .map_err(cancel_at(stage))?;
                (order != Ordering::Greater).then_some((order, kind))
            };
            if hit.is_some() { count = count.checked_add(1).ok_or_else(capacity_error)?; }
            round_table::record(marks, i, hit)?;
        }
        Ok(count)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::ClearanceParameter;
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;

    #[test]
    fn empty_and_nonempty_publications_observe_cancellation_and_release_the_batch() {
        let p = |x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap();
        let t = ClearanceParameter::from_ratio(1, 2).unwrap();
        let source = ClearancePoint::on_segment([p(0), p(1)], t);
        let target = RoundClearanceTarget {
            support: ClearanceSupport::Point(p(5)), diameter_nm: 2, threshold_nm: 2,
        };
        let targets = [target; 3];
        for diameter in [3, 0] {
            let state = CancellationState::new();
            let token = state.token();
            let ledger = source.ledger_for(controls().unwrap(), size_of_val(&targets), token).unwrap();
            let s = ledger.snapshot();
            assert_eq!(s.borrowed, (size_of_val(&targets) + token.borrowed_state_bytes()) as u64);
            if diameter > 0 {
                let limited = ResourceLedger::new(s.borrowed, s.exit, s.high_water, s.high_water).unwrap();
                let error = publish(source, diameter, &targets, &limited, token, || panic!("不得提交"))
                    .err().unwrap();
                assert_eq!(error.code, ErrorCode::BudgetExceeded);
                let after = limited.snapshot();
                assert_eq!((after.state, after.used, after.pending), (LedgerState::Sealed, after.exit, 0));
            }
            let error = publish(source, diameter, &targets, &ledger, token, || state.request_cancel())
                .err().unwrap();
            assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
            let after = ledger.snapshot();
            assert_eq!((after.state, after.used, after.pending), (LedgerState::Sealed, after.exit, 0));
        }
    }
}
