//! 一个精确行程点上的闭盘到一批异宽闭支撑材料的全部最近来源。

use super::{ClearanceFeet, ClearancePoint, ClearanceSupport};
use super::{ClearanceFootKind, coordinate::Projection, distance::Distance, nearest, nearest_check};
use crate::error::{cancel_at, capacity_error, observe_at, rejected};
use core::{cmp::Ordering, mem::{size_of, size_of_val}};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::SharedBuffer;
use cosmos_region_boundary::{clearance_feet, clearance_nearest::{self, decode}};
use cosmos_runtime::{PreparedResult, ResourceLedger};

/// 以点、闭段、闭弧或整圆周为支撑，按给定直径加宽。零直径为空材料。
#[derive(Clone, Copy)]
pub struct RoundSupport {
    pub support: ClearanceSupport,
    pub diameter_nm: u32,
}

/// 借用原目标，保留全部达到最小材料净距的目标原号。
pub struct NearestRoundSupports<'a> {
    source: ClearancePoint,
    diameter_nm: u32,
    targets: &'a [RoundSupport],
    words: SharedBuffer<u64>,
}

impl<'a> NearestRoundSupports<'a> {
    pub fn source(&self) -> ClearancePoint { self.source }
    pub fn source_diameter_nm(&self) -> u32 { self.diameter_nm }
    pub fn targets(&self) -> &'a [RoundSupport] { self.targets }
    pub fn len(&self) -> usize { self.words.len() }
    pub fn is_empty(&self) -> bool { self.words.is_empty() }

    /// 按结果序号取原号和中心支撑的完整最近足点，越界返回 None。足点不表示材料见证。
    pub fn get(&self, index: usize) -> Option<(u32, ClearanceFeet)> {
        let (id, kind) = decode(*self.words.as_slice().get(index)?)?;
        let support = self.targets.get(id as usize)?.support;
        Some((id, ClearanceFeet::from_verified(self.source, support, kind)))
    }

    /// 按原输入顺序读取全部最近来源，O(K) 时间，无额外申请。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (u32, ClearanceFeet)> + '_ {
        (0..self.len()).map(|i| self.get(i).expect("原号和原支撑类别已经核验"))
    }
}

impl ClearancePoint {
    /// 找到离以本点为中心的圆盘净距最小的全部目标。交叠和接触均达到零净距。
    pub fn nearest_round_among(
        self, source_diameter_nm: u32, targets: &[RoundSupport],
    ) -> Result<Option<NearestRoundSupports<'_>>> {
        self.nearest_round_among_with_cancel(source_diameter_nm, targets, CancellationToken::empty())
    }

    /// @brief 逐目标比较实际闭材料净距，奇数直径保留半纳米半径。
    /// @pre 同坐标系，直径以整纳米输入，目标数适合 u32。包括空材料在内均须使用合法支撑。
    /// @post 任一侧全空返回 None。非法目标报原号，取消或资源失败无部分值。重复来源不合并。
    /// @complexity M 个目标、K 个并列来源，O(M) 次定域运算，暂存 M 个 u64 和固定数值区，
    /// 冻结载荷 K 个 u64。同步独占暂存，结果存续期间借用本次原切片。
    pub fn nearest_round_among_with_cancel<'a>(
        self, source_diameter_nm: u32, targets: &'a [RoundSupport], cancel: CancellationToken<'_>,
    ) -> Result<Option<NearestRoundSupports<'a>>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let count = u32::try_from(targets.len()).map_err(|_| capacity_error())?;
        let ledger = self.ledger_for(controls()?, size_of_val(targets), cancel)?;
        publish(self, source_diameter_nm, targets, count, &ledger, cancel, || {})
    }
}

fn controls() -> Result<u64> {
    // 沿用最近来源的前缀表、冻结交付与距离控制。另计异宽输入、额外参数和最深消根分支。
    let extra = size_of::<(
        [RoundSupport; 30], [Result<Option<NearestRoundSupports<'_>>>; 8],
        [Result<Option<PreparedResult<'_, u64>>>; 6], [Result<Ordering>; 24],
        [i128; 200], [usize; 144], [u32; 32], [Error; 16], [CancellationToken<'_>; 10],
    )>() as u64;
    nearest::controls()?.checked_add(extra).ok_or_else(capacity_error)
}

fn publish<'a>(
    source: ClearancePoint, diameter_nm: u32, targets: &'a [RoundSupport], count: u32,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<Option<NearestRoundSupports<'a>>> {
    let result = prepare(source, diameter_nm, targets, count, ledger, cancel).and_then(|candidate| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let Some(prepared) = candidate else { return Ok(None); };
        let words = prepared.finish_for_return().map_err(|(e, _)| e)?;
        Ok(Some(NearestRoundSupports { source, diameter_nm, targets, words }))
    });
    if !matches!(result, Ok(Some(_))) { ledger.seal()?; }
    result
}

type Item = (RoundSupport, ClearanceFootKind);

fn order(
    work: &mut Distance<'_, '_>, source: u32, (a, ka): Item, (b, kb): Item,
) -> Result<Ordering> {
    work.round_order(source, ((a.support, ka), a.diameter_nm), ((b.support, kb), b.diameter_nm))
}

fn prepare<'l>(
    source: ClearancePoint, diameter: u32, targets: &[RoundSupport], count: u32,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<PreparedResult<'l, u64>>> {
    let mut active = false;
    for (i, t) in targets.iter().enumerate() {
        observe_at(cancel, ErrorStage::InputValidation)?;
        t.support.validate().map_err(|e| Error { input_index: Some(i as u64), ..e })?;
        active |= t.diameter_nm != 0;
    }
    if diameter == 0 || !active { return Ok(None); }
    let frozen = source.expression().project(ledger, cancel, |sign| {
        let mut work = Distance::new(source, ledger, cancel)?;
        let at = |i: u32| targets.get(i as usize).copied().ok_or_else(rejected);
        let stage = ErrorStage::CandidateConstruction;
        observe_at(cancel, stage)?;
        let candidate = clearance_nearest::build_present(
            count,
            |i| {
                let t = at(i)?;
                if t.diameter_nm == 0 { return Ok(None); }
                clearance_feet::select(t.support, &mut *sign).map(Some)
            },
            |(i, a), (j, b)| order(&mut work, diameter, (at(i)?, a), (at(j)?, b)),
            ledger, cancel,
        ).map_err(cancel_at(stage))?;
        verify(targets, diameter, candidate.as_slice(), sign, &mut work, cancel)
            .map_err(cancel_at(ErrorStage::CandidateValidation))?;
        Ok(candidate)
    })?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    frozen.try_prepare_shared().map(Some).map_err(|(e, _)| e)
}

/// 冻结首项只作待证的上界。每个非空目标与首项比较，包括前缀扫描淘汰的项。
fn verify(
    targets: &[RoundSupport], diameter: u32, words: &[u64], sign: &mut Projection<'_>,
    work: &mut Distance<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    nearest_check::verify_present(
        targets, words, sign, |t| (t.diameter_nm > 0).then_some(t.support),
        |a, b| order(work, diameter, a, b), cancel,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::ClearanceParameter;
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;

    fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

    fn origin() -> ClearancePoint {
        ClearancePoint::on_segment([p(0, 0), p(1, 0)], ClearanceParameter::from_ratio(0, 1).unwrap())
    }

    #[test]
    fn empty_slots_missing_ties_and_signed_ranking_are_rejected() {
        let source = origin();
        let disk = |x, diameter_nm| RoundSupport { support: ClearanceSupport::Point(p(x, 0)), diameter_nm };
        let targets = [disk(1, 0), disk(8, 6), disk(6, 2), disk(6, 1)];
        let cancel = CancellationToken::empty();
        let ledger = source.ledger_for(controls().unwrap(), size_of_val(&targets), cancel).unwrap();
        source.expression().project(&ledger, cancel, |sign| {
            let mut work = Distance::new(source, &ledger, cancel)?;
            let mut check = |d, words: &[u64]| verify(&targets, d, words, sign, &mut work, cancel);
            check(2, &[1, 2])?;
            for bad in [&[][..], &[0, 1, 2], &[1], &[2], &[1, 1], &[2, 1], &[1, 2, 3], &[3], &[1, 2 | (4 << 32)]] {
                assert_eq!(check(2, bad).unwrap_err().code, ErrorCode::CandidateRejected);
            }
            check(12, &[1, 2, 3])?;
            assert_eq!(check(12, &[1, 2]).unwrap_err().code, ErrorCode::CandidateRejected);
            Ok(())
        }).unwrap();
        ledger.seal().unwrap();
    }

    #[test]
    fn radical_distance_growth_and_late_cancellation_leave_no_live_owner() {
        // 0/100 仍为原点，保留分母令普通距离比较的中间平方也超出 i128。
        let t = ClearanceParameter::from_ratio(0, 100).unwrap();
        let source = ClearancePoint::on_segment([p(0, 0), p(1, 0)], t);
        let ring = |x, diameter_nm| RoundSupport {
            support: ClearanceSupport::Circle { center: p(x, 0), through: p(x+10_000_000, 10_000_000) },
            diameter_nm,
        };
        let targets = [ring(100_000_000, 40_000_000), ring(90_000_000, 20_000_000)];
        let state = CancellationState::new();
        let token = state.token();
        let ledger = source.ledger_for(controls().unwrap(), size_of_val(&targets), token).unwrap();
        let s = ledger.snapshot();
        assert_eq!(s.borrowed, (size_of_val(&targets) + token.borrowed_state_bytes()) as u64);
        // 先容纳普通距离表，再拒绝较大的异宽表。以各表载荷核对实际峰值。
        let small = cosmos_region_boundary::foot_coordinate::distance_words().unwrap() as u64 * 4;
        let large = cosmos_region_boundary::foot_coordinate::shifted_words().unwrap() as u64 * 4;
        let base = s.exit + s.borrowed;
        let limit = s.exit + s.borrowed + 3 * 1024 * 1024;
        let limited = ResourceLedger::new(s.borrowed, s.exit, limit, limit).unwrap();
        let err = publish(source, 2, &targets, 2, &limited, token, || panic!("禁止提交")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        let err = publish(source, 2, &targets, 2, &ledger, token, || state.request_cancel()).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        assert!(limited.snapshot().high_water >= base + small);
        assert!(base + large > limit);
        let peak = ledger.snapshot().high_water;
        assert!(peak >= base + large && peak < base + small + large);
        for snap in [ledger.snapshot(), limited.snapshot()] {
            assert_eq!((snap.state, snap.used, snap.pending), (LedgerState::Sealed, snap.exit, 0));
        }
    }
}
