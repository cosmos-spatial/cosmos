//! 从最小裕量图中已验的真实位置逐目标读取状态和完整足点。
use super::{ClearanceCounts, ClearanceFeet, ClearanceFootKind, ClearanceObstacle, distance, feet, location};
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::RouteLocation;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer, SharedBuffer, shared_query_control_cost};
use cosmos_region_boundary::clearance_nearest::{kind_code, read_kind};
use cosmos_runtime::{
    BudgetedBuffer, PreparedResult, ResourceLedger, resource_entry_control_cost, shared_result_control_cost,
};

type Location<'m> = RouteLocation<'m, &'m [ClearanceObstacle]>;

/// 原目标顺序的三态比较表，绑定来参和目标。单个足点集可按值独立保存。
pub struct RouteStates<'m> {
    location: Location<'m>,
    counts: ClearanceCounts,
    values: SharedBuffer<u8>,
}

impl<'m> RouteStates<'m> {
    pub fn location(&self) -> Location<'m> { self.location }
    pub fn targets(&self) -> &'m [ClearanceObstacle] { self.location.targets() }
    pub fn counts(&self) -> ClearanceCounts { self.counts }
    pub fn len(&self) -> usize { self.values.len() }
    pub fn is_empty(&self) -> bool { self.values.is_empty() }

    /// O(1) 按原目标号读取与自身阈值的比较及全部最近足点。越界返回 None。
    pub fn get(&self, index: usize) -> Option<(Ordering, ClearanceFeet)> {
        let (order, kind) = decode(*self.values.as_slice().get(index)?)?;
        let support = self.targets().get(index)?.support;
        Some((order, ClearanceFeet::from_verified(self.location.point(), support, kind)))
    }

    /// 逐项给出原目标号、比较和足点集。保留重复的目标和被更小裕量遮蔽的等号。
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (u32, Ordering, ClearanceFeet)> + '_ {
        (0..self.len()).map(|i| {
            let (relation, feet) = self.get(i).expect("原目标状态已逐项核验");
            (i as u32, relation, feet)
        })
    }
}

impl<'m> RouteLocation<'m, &'m [ClearanceObstacle]> {
    /// 只对非空目标组的已定位位置展开全部目标，包含不改变最小关系的来源。
    pub fn states(self) -> Result<RouteStates<'m>> {
        self.states_with_cancel(CancellationToken::empty())
    }

    /// @brief 在调用者指定的位置求全部目标的三态与完整最近足点。开区间不取左端代替。
    /// @pre 当前原图已签发，原位置及目标顺序由同一借用绑定。
    /// @post 接头保留本次来参，足点保持原支撑身份。预算、核验或取消失败不交付前缀。
    /// @complexity M 个目标，O(M) 次定域精确查询，冻结载荷 M 个字节。
    /// @thread_safety 同步只读，方向与距离各复用一份独占字区，距离区仅在定宽未决时申请。
    pub fn states_with_cancel(self, cancel: CancellationToken<'_>) -> Result<RouteStates<'m>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let bytes = self.borrowed(cancel)?;
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let fixed = self.point().controls(controls()?)?;
        let ledger = ResourceLedger::new(bytes, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        run(self, &ledger, cancel, || {})
    }
}

fn controls() -> Result<u64> {
    let local = size_of::<(
        [Location<'_>; 14], [Result<RouteStates<'_>>; 7], [ClearanceCounts; 10],
        [Result<PreparedResult<'_, u8>>; 6], [LoanBuffer<'_, u8>; 4],
        [Result<BudgetedBuffer<'_, u8, Building>>; 4], [Result<BudgetedBuffer<'_, u8, Frozen>>; 5],
        [ClearanceObstacle; 16], [Result<(Ordering, ClearanceFootKind)>; 14],
        [Error; 24], [CancellationToken<'_>; 24], [usize; 112], [u64; 40],
    )>() as u64;
    [local, feet::controls(), distance::controls(), shared_query_control_cost::<u64>()?,
        resource_entry_control_cost::<u8>()?, shared_result_control_cost::<u8>()?]
        .into_iter().try_fold(0, |n, x| u64::checked_add(n, x).ok_or_else(capacity_error))
}

fn run<'m>(
    place: Location<'m>, ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RouteStates<'m>> {
    let result = prepare(place, ledger, cancel).and_then(|(prepared, counts)| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let values = prepared.finish_for_return().map_err(|(error, _)| error)?;
        Ok(RouteStates { location: place, counts, values })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn encode(value: Ordering, kind: ClearanceFootKind) -> u8 {
    let sign = match value { Less => 0, Equal => 1, Greater => 2 };
    (kind_code(kind) << 2) | sign
}

fn decode(byte: u8) -> Option<(Ordering, ClearanceFootKind)> {
    Some((location::decode(byte & 3)?, read_kind(byte >> 2)?))
}

/// 当前原号必须是刚追加的一项。后续只追加，原位冻结不复制已核对的初始化前缀。
fn check_item(prefix: &[u8], j: usize, relation: Ordering, kind: ClearanceFootKind) -> Result<()> {
    require(j.checked_add(1) == Some(prefix.len()))?;
    require(prefix.get(j).copied().and_then(decode) == Some((relation, kind)))
}

fn prepare<'l>(
    place: Location<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(PreparedResult<'l, u8>, ClearanceCounts)> {
    let point = place.point();
    let targets = place.targets();
    let layout = BufferLayout::for_capacity(u64::try_from(targets.len()).map_err(|_| capacity_error())?)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, layout)?;
    let verify = ErrorStage::CandidateValidation;
    point.expression().project(ledger, cancel, |sign| {
        let mut work = distance::Distance::new(point, ledger, cancel)?;
        let mut loan = buffer.loan();
        for (j, target) in targets.iter().enumerate() {
            let kind = feet::verified_kind(target.support, sign, cancel)?;
            observe_at(cancel, verify)?;
            let relation = work.threshold((target.support, kind), u64::from(target.threshold_nm))
                .map_err(cancel_at(verify))?;
            loan.append(encode(relation, kind))?;
            check_item(loan.as_slice(), j, relation, kind)?;
        }
        Ok(())
    })?;
    let frozen = buffer.freeze(targets.len()).map_err(|(e, _)| e)?;
    let counts = summarize(place, frozen.as_slice(), cancel)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let prepared = frozen.try_prepare_shared().map_err(|(e, _)| e)?;
    Ok((prepared, counts))
}

/// 额外核对原图的最小裕量。逐项的独立类别与距离证据已在本次原位封存前绑定。
fn summarize(place: Location<'_>, words: &[u8], cancel: CancellationToken<'_>) -> Result<ClearanceCounts> {
    let total = u32::try_from(place.targets().len()).map_err(|_| capacity_error())?;
    require(total > 0 && words.len() == place.targets().len())?;
    let mut counts = ClearanceCounts { total, less: 0, equal: 0 };
    for &byte in words {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        // 每项属于唯一一类，计数之和不超过已验的总数。
        match decode(byte).ok_or_else(rejected)?.0 {
            Less => counts.less += 1,
            Equal => counts.equal += 1,
            Greater => (),
        }
    }
    require(counts.minimum_margin() == Some(place.relation()))?;
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{ClearanceSupport, RouteDomain, RoutePiece, publish_route_margin_profile};
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;
    use ClearanceFootKind::{Point as Fixed, Radial, WholeSupport};

    fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

    fn sample() -> ([RoutePiece; 1], [ClearanceObstacle; 2]) {
        let a = p(0, 0);
        let targets = [
            ClearanceObstacle { support: ClearanceSupport::Point(a), threshold_nm: 1 },
            ClearanceObstacle { support: ClearanceSupport::Circle { center: a, through: p(5, 0) }, threshold_nm: 5 },
        ];
        ([RoutePiece::Line([a, p(10, 0)])], targets)
    }

    #[test]
    fn a_permutation_with_an_unchanged_minimum_cannot_pass_the_original_slot_check() {
        let (pieces, targets) = sample();
        let token = CancellationToken::empty();
        let map = publish_route_margin_profile(&pieces, RouteDomain::Travel, &targets, token, 0).unwrap();
        let pos = map.locate(map.get(0).unwrap().position()).unwrap();
        let a = encode(Less, Fixed);
        let b = encode(Equal, WholeSupport);
        let summary = |bytes: &[u8]| summarize(pos, bytes, token);
        assert_eq!(summary(&[a, b]).unwrap(), summary(&[b, a]).unwrap());
        assert_eq!(check_item(&[b], 0, Less, Fixed).unwrap_err().code, ErrorCode::CandidateRejected);
        assert_eq!(check_item(&[b, a], 1, Equal, WholeSupport).unwrap_err().code, ErrorCode::CandidateRejected);
        let wrong = encode(Equal, Radial);
        assert_eq!(check_item(&[a, wrong], 1, Equal, WholeSupport).unwrap_err().code, ErrorCode::CandidateRejected);
        assert_eq!(check_item(&[a, b], 0, Less, Fixed).unwrap_err().code, ErrorCode::CandidateRejected);
        for row in [&[a][..], &[a, 3], &[a, 28], &[a, u8::MAX], &[b, b], &[a, b, a]] {
            assert_eq!(summary(row).unwrap_err().code, ErrorCode::CandidateRejected);
        }
    }

    #[test]
    fn aggregate_borrow_and_result_are_accounted_once_even_on_late_cancel() {
        let (pieces, targets) = sample();
        let token = CancellationState::new();
        let map = publish_route_margin_profile(&pieces, RouteDomain::Travel, &targets, token.token(), 0).unwrap();
        let location = map.locate(map.get(0).unwrap().position()).unwrap();
        let bytes = location.borrowed(token.token()).unwrap();
        let raw = core::mem::size_of_val(&map) + core::mem::size_of_val(&pieces)
            + core::mem::size_of_val(&targets) + token.token().borrowed_state_bytes();
        assert_eq!(bytes, raw as u64 + map.cost().result_allocation_bytes);
        let fixed = location.point().controls(controls().unwrap()).unwrap();
        let ledger = ResourceLedger::new(bytes, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let e = run(location, &ledger, token.token(), || { token.request_cancel(); }).err().unwrap();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        let bound = ledger.snapshot().high_water - 1;
        let short = ResourceLedger::new(bytes, fixed, bound, bound).unwrap();
        let retry = CancellationState::new();
        let e = run(location, &short, retry.token(), || panic!("费用不足不得提交")).err().unwrap();
        assert_eq!(e.code, ErrorCode::BudgetExceeded);
        for snapshot in [ledger.snapshot(), short.snapshot()] {
            assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, snapshot.exit, 0));
        }
    }
}
