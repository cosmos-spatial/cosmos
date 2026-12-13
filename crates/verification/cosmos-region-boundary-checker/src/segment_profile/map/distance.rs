//! 在同一次调用、同一精确位置上比较最短距离。所有目标顺序复用一个按需字区。

use super::{ClearanceFeet, ClearanceFootKind, ClearancePoint, ClearanceSupport};
use crate::error::{cancel_at, observe_at, rejected};
use core::{cmp::Ordering, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_region_boundary::foot_coordinate::{self, Measure, Source};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) type Feature = (ClearanceSupport, ClearanceFootKind);

pub(super) struct Distance<'l, 'c> {
    source: Source,
    words: Option<BudgetedScratch<'l, u32>>,
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'c>,
}

impl<'l, 'c> Distance<'l, 'c> {
    pub(super) fn new(
        point: ClearancePoint, ledger: &'l ResourceLedger, cancel: CancellationToken<'c>,
    ) -> Result<Self> {
        Ok(Self { source: point.expression().algebraic()?, words: None, ledger, cancel })
    }

    pub(super) fn order(&mut self, a: Feature, b: Feature) -> Result<Ordering> {
        self.compare(a, Measure::Target(b.0, b.1))
    }

    /// 仅用于同一真点已经核验的完整足点类别，按原阈值判号。
    pub(super) fn threshold(&mut self, feature: Feature, threshold: u64) -> Result<Ordering> {
        self.compare(feature, Measure::Threshold(threshold))
    }

    /// 批量调用已排除空材料。沿用单对的半纳米界和零净距截断。
    pub(super) fn round(
        &mut self, feature: Feature, a: u32, b: u32, threshold: u64,
    ) -> Result<Ordering> {
        let bound = round_bound(a, b, threshold).ok_or_else(rejected)?;
        Ok(clip(self.compare(feature, bound)?, threshold == 0))
    }

    /// 比较两个非空目标的截断净距。覆盖和接触先归为同一层，只有两个正净距才能抵消源半径。
    pub(super) fn round_order(
        &mut self, diameter: u32, (a, wa): (Feature, u32), (b, wb): (Feature, u32),
    ) -> Result<Ordering> {
        let x = self.round(a, diameter, wa, 0)?;
        let y = self.round(b, diameter, wb, 0)?;
        if x == Ordering::Equal || y == Ordering::Equal { return Ok(x.cmp(&y)); }
        if wa == wb { return self.order(a, b); }
        let (left, right) = if wa > wb { (a, b) } else { (b, a) };
        let order = foot_coordinate::compare_shifted(
            self.source, left, right, wa.abs_diff(wb),
            || {
                let count = foot_coordinate::shifted_words()?;
                // 运算间没有行号存活。先释放较小暂存，再用同一账目扩充到异宽判号所需大小。
                if self.words.as_ref().is_some_and(|x| x.as_slice().len() < count) {
                    drop(self.words.take());
                }
                if self.words.is_none() {
                    self.words = Some(BudgetedScratch::try_allocate_filled(self.ledger, count, 0u32, self.cancel)
                        .map_err(cancel_at(ErrorStage::ResourceAdmission))?);
                }
                Ok(self.words.as_mut().ok_or_else(rejected)?.as_mut_slice())
            }, self.cancel,
        )?;
        Ok(if wa > wb { order } else { order.reverse() })
    }

    fn compare(&mut self, left: Feature, right: Measure) -> Result<Ordering> {
        if let Some(order) = foot_coordinate::try_fixed_distance(self.source, left, right, self.cancel)? {
            return Ok(order);
        }
        let words = words(&mut self.words, self.ledger, self.cancel)?;
        foot_coordinate::compare_distance(self.source, left, right, words, self.cancel)
    }
}

/// @brief 以整纳米焊盘中心为静止源。足点类别须由相同中心与原片支撑独立核验。
/// @pre 两个直径为正。调用者在同一账目内独占并最终归还字区。
/// @post 每次从原中心恢复表达式，只把暂存所有权交还调用端。失败不返回近似值。
/// @complexity 每个闭盒对至多一次半纳米距离比较，不为每个中心重建账目。
pub(in crate::segment_profile) fn pad_order<'l>(
    center: cosmos_pointset_checker::Point, feature: Feature, diameters: [u32; 2], threshold: u64,
    slot: &mut Option<BudgetedScratch<'l, u32>>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let zero = cosmos_region_boundary::segment_profile::Parameter::ratio(0, 1);
    let source = Source::Line([center; 2], zero);
    from_source(source, feature, diameters, threshold, slot, ledger, cancel)
}

/// 已验片内最小值与同一原参数的特征配对，保留原始表达式及两侧半纳米半径。
pub(in crate::segment_profile) fn sample_order<'l>(
    point: ClearancePoint, feature: Feature, diameters: [u32; 2], threshold: u64,
    slot: &mut Option<BudgetedScratch<'l, u32>>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    from_source(point.expression().algebraic()?, feature, diameters, threshold, slot, ledger, cancel)
}

fn from_source<'l>(
    source: Source, feature: Feature, diameters: [u32; 2], threshold: u64,
    slot: &mut Option<BudgetedScratch<'l, u32>>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let mut work = Distance { source, words: slot.take(), ledger, cancel };
    let result = work.round(feature, diameters[0], diameters[1], threshold);
    *slot = work.words;
    result
}

/// 圆行程上已验的最小中心距与半径之和比较。保留截断前的严格小于，供普通交判维。
/// 参数与特征绑定在同一次获胜取样。复用本批独占字区，错误时交还所有者。
pub(in crate::segment_profile) fn radius_order<'l>(
    point: ClearancePoint, feature: Feature, [a, b]: [u32; 2],
    slot: &mut Option<BudgetedScratch<'l, u32>>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let source = point.expression().algebraic()?;
    let bound = round_bound(a, b, 0).ok_or_else(rejected)?;
    let mut work = Distance { source, words: slot.take(), ledger, cancel };
    let result = work.compare(feature, bound);
    *slot = work.words;
    result
}

/// 仅在定宽未决时借用同一账目的一份距离字区，候选与核验顺序复用。
pub(in crate::segment_profile) fn words<'a,'l>(
    slot: &'a mut Option<BudgetedScratch<'l,u32>>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<&'a mut [u32]> {
    if slot.is_none() {
        let count = foot_coordinate::distance_words()?;
        *slot = Some(BudgetedScratch::try_allocate_filled(ledger, count, 0u32, cancel)
            .map_err(cancel_at(ErrorStage::ResourceAdmission))?);
    }
    Ok(slot.as_mut().ok_or_else(rejected)?.as_mut_slice())
}

// 另有 point.ledger 计入的实根运算与比较暂存控制。批量调用同时持有方向和距离两份字区。
pub(in crate::segment_profile) fn controls() -> u64 {
    size_of::<(
        [Result<Distance<'_, '_>>; 6], [Result<BudgetedScratch<'_, u32>>; 5],
        [Source; 12], [Feature; 24], [Measure; 12], [ClearanceFeet; 8], [Error; 20],
        [CancellationToken<'_>; 16], [Result<Option<Ordering>>; 20], [u128; 8], [u32; 8],
        // 定宽齐次点、交叉乘、两个目标的局部量和有条件消根中间量。
        [i128; 176], [usize; 240],
    )>() as u64
}

impl ClearanceFeet {
    /// 比较真实最短距离与整纳米阈值。离散并列和连续族中每个足点均达到同一距离。
    pub fn compare_distance_nm(self, threshold: u64) -> Result<Ordering> {
        self.compare_distance_nm_with_cancel(threshold, CancellationToken::empty())
    }

    /// @brief 由已验源点、目标支撑和完整足点类别读取距离次序。
    /// @post 精确相切或重合保留等号。失败和取消均无判定。
    /// @complexity 固定次数代数判号，单次调用独占工作区，不枚举连续族。
    pub fn compare_distance_nm_with_cancel(
        self, threshold: u64, cancel: CancellationToken<'_>,
    ) -> Result<Ordering> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let ledger = self.source().ledger(controls(), cancel)?;
        publish(self, Some(Measure::Threshold(threshold)), false, &ledger, cancel, || {})?
            .ok_or_else(rejected)
    }

    /// 将实际行程点扩为圆盘，将目标支撑按直径等宽加粗，比较两者的材料净距和阈值。
    /// 任一直径为零时该侧二维材料为空，返回 None。接触和交叠的净距都是零。
    pub fn compare_round_clearance_nm(
        self, source_diameter_nm: u32, target_diameter_nm: u32, threshold_nm: u64,
    ) -> Result<Option<Ordering>> {
        self.compare_round_clearance_nm_with_cancel(
            source_diameter_nm, target_diameter_nm, threshold_nm, CancellationToken::empty(),
        )
    }

    /// @brief 正直径圆盘与点、段、弧或整圆周的闭圆盘缓冲之间的最小净距比较。
    /// @pre 直径和阈值为整纳米，奇数直径的半纳米半径按实值保留。源点和支撑已经核验。
    /// @post 只交付比较结果。原支撑足点仍属于中心几何。资源不足或取消均返回错误。
    /// @complexity 固定次数精确代数运算，定宽不足时按需借用一次独占字区，不构造材料区域。
    pub fn compare_round_clearance_nm_with_cancel(
        self, source_diameter_nm: u32, target_diameter_nm: u32, threshold_nm: u64,
        cancel: CancellationToken<'_>,
    ) -> Result<Option<Ordering>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let ledger = self.source().ledger(controls(), cancel)?;
        let bound = round_bound(source_diameter_nm, target_diameter_nm, threshold_nm);
        publish(self, bound, threshold_nm == 0, &ledger, cancel, || {})
    }
}

fn round_bound(a: u32, b: u32, threshold: u64) -> Option<Measure> {
    (a != 0 && b != 0).then(|| {
        // 两个半径的和再加净距阈值，以半纳米为单位，小于 2^66。
        let diameters = u128::from(a) + u128::from(b);
        Measure::HalfNanometers(diameters + 2 * u128::from(threshold))
    })
}

fn clip(order: Ordering, clip_zero: bool) -> Ordering {
    if clip_zero { order.max(Ordering::Equal) } else { order }
}

/// 只在材料净距与零比较时截断负差值。材料为空时仍执行同一提交取消检查。
fn publish(
    feet: ClearanceFeet, bound: Option<Measure>, clip_zero: bool, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<Option<Ordering>> {
    let stage = ErrorStage::CandidateValidation;
    let result = bound.map(|right| {
        observe_at(cancel, stage)?;
        let mut work = Distance::new(feet.source(), ledger, cancel)?;
        work.compare((feet.target(), feet.kind()), right).map_err(cancel_at(stage))
    }).transpose();
    ledger.seal()?;
    let order = result?.map(|v| clip(v, clip_zero));
    before_commit();
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region_boolean::WORKING_SET_LIMIT;
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_region_boundary::{arc_profile::Root, segment_profile::Parameter};
    use cosmos_support_checker::DirectedFragment;

    fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

    fn arc(root: Root) -> Source {
        Source::Circular { center: [0,0], u: [5,0], w: [0,5], root }
    }

    #[test]
    fn an_explicit_fraction_and_both_linear_signs_match_the_radical_evaluation() {
        use ClearanceFootKind::{Point as Fixed, Radial, SegmentInterior};
        let cancel = CancellationToken::empty();
        let ledger = ResourceLedger::new(0,controls(),WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
        let mut scratch = BudgetedScratch::try_allocate_filled(
            &ledger,foot_coordinate::distance_words().unwrap(),0u32,cancel,
        ).unwrap();
        let ray = (ClearanceSupport::Circle { center: p(0,0), through: p(2,0) },Radial);
        let segment = DirectedFragment::Segment { start: [0,-8], end: [0,8] };
        let projection = (ClearanceSupport::Fragment(segment), SegmentInterior);
        let fixed = (ClearanceSupport::Point(p(0,0)), Fixed);
        let root = Root::ratio(1,2);
        let mut negative = root;
        negative.form.b = -negative.form.b;
        negative.form.c = -negative.form.c;
        // 两个一次式均给出 (3,4)，到半径 2 的圆和纵轴的真实距离都为 3。
        let line = Source::Line([p(-1,4),p(5,4)],Parameter::ratio(2,3));
        for source in [line, arc(root), arc(negative)] {
            for (left, right, expected) in [
                (ray, Measure::Target(projection.0,projection.1), Ordering::Equal),
                (projection, Measure::Target(fixed.0,fixed.1), Ordering::Less),
                (fixed, Measure::Threshold(4), Ordering::Greater),
                (ray, Measure::Threshold(3), Ordering::Equal),
                (ray, Measure::HalfNanometers(5), Ordering::Greater),
                (projection, Measure::HalfNanometers(6), Ordering::Equal),
                (fixed, Measure::HalfNanometers(11), Ordering::Less),
            ] {
                let direct = foot_coordinate::try_fixed_distance(source,left,right,cancel).unwrap();
                let full = foot_coordinate::compare_distance(source,left,right,scratch.as_mut_slice(),cancel).unwrap();
                assert_eq!((direct,full),(Some(expected),expected));
            }
        }
        // 大分母在构造齐次位置时越出 i128，通用路径仍精确判半径差为 3。
        let source = arc(Root::ratio(1,u64::MAX));
        let right = Measure::Threshold(3);
        assert_eq!(foot_coordinate::try_fixed_distance(source,ray,right,cancel).unwrap(),None);
        let value = foot_coordinate::compare_distance(source,ray,right,scratch.as_mut_slice(),cancel).unwrap();
        assert_eq!(value, Ordering::Equal);
        // 坐标可表示，径向消根时才超过定宽，结果不能截断。
        let large = Source::Line([p(1_000_000_000,0);2], Parameter::ratio(1,5));
        let other = Measure::Target(ClearanceSupport::Point(p(999_999_999,0)),Fixed);
        assert_eq!(foot_coordinate::try_fixed_distance(large,ray,other,cancel).unwrap(),None);
        let value = foot_coordinate::compare_distance(large,ray,other,scratch.as_mut_slice(),cancel).unwrap();
        assert_eq!(value,Ordering::Greater);
        drop(scratch);
        ledger.seal().unwrap();
    }

    #[test]
    fn cancellation_and_contract_errors_do_not_request_an_algebraic_retry() {
        let source = arc(Root::ratio(1,2));
        let wrong = (ClearanceSupport::Point(p(0,0)),ClearanceFootKind::Radial);
        let token = CancellationState::new();
        let compare = || foot_coordinate::try_fixed_distance(source,wrong,Measure::Threshold(3),token.token());
        assert_eq!(compare().unwrap_err().code,ErrorCode::ContractMismatch);
        token.request_cancel();
        assert_eq!(compare().unwrap_err().code,ErrorCode::Cancelled);
    }

    #[test]
    fn round_scalar_budget_and_commit_failures_do_not_fabricate_empty_material() {
        use crate::arc_profile::ArcClearanceParameter;
        use cosmos_intersection::ArcDirection;
        use cosmos_region_boundary::arc_profile::{CircleTraversal, CircularSource};
        use cosmos_runtime::LedgerState;
        let path = CircleTraversal { center: p(0,0), start: p(5,0), direction: ArcDirection::Clockwise };
        let t = ArcClearanceParameter::from_chart_ratio(0, u64::MAX-1, u64::MAX).unwrap();
        let source = ClearancePoint::on_circular(CircularSource::Traversal(path), t);
        let feet = ClearanceFeet::fixed_point(source, p(0,0));
        let state = CancellationState::new();
        let ledger = source.ledger(controls(), state.token()).unwrap();
        let s = ledger.snapshot();
        let limited = ResourceLedger::new(s.borrowed, s.exit, s.high_water, s.high_water).unwrap();
        let right = Some(Measure::HalfNanometers(10));
        let e = publish(feet, right, false, &limited, state.token(), || panic!("预算不足")).unwrap_err();
        assert_eq!(e.code, ErrorCode::BudgetExceeded);
        let e = publish(feet, right, false, &ledger, state.token(), || state.request_cancel()).unwrap_err();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for s in [ledger.snapshot(), limited.snapshot()] {
            assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
        }
        let empty = CancellationState::new();
        let ledger = source.ledger(controls(), empty.token()).unwrap();
        let e = publish(feet, None, true, &ledger, empty.token(), || empty.request_cancel()).unwrap_err();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        assert_eq!(feet.compare_round_clearance_nm(3, 1, 3).unwrap(), Some(Ordering::Equal));
    }
}
