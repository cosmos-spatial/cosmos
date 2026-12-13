//! 在相同原行程上求单对最小值，以独立的全称条件核销批次原号。

use super::{SegmentNearestPositions, check::{self, Sample}, entry, minimum::Minimum::{self, At, Contact}};
use super::super::{ClearanceSupport, entry as profile, map::{distance, workspace}};
use crate::clearance_bounds::Source;
use crate::error::{rejected, require};
use super::super::sources::Rank;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{foot_coordinate, segment_profile::{Exact, Query}};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 一次调用拥有两份惰性字区。每次判号从原输入构造，决不让行号逃逸。
pub(super) struct Ranking<'a,'l,'c> {
    source: [Point; 2],
    bounds: Source,
    targets: &'a [ClearanceSupport],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'c>,
    profile: Option<BudgetedScratch<'l,u32>>,
    distance: Option<BudgetedScratch<'l,u32>>,
}

impl<'a,'l,'c> Rank<'a,'l,'c> for Ranking<'a,'l,'c> {
    type Source = [Point; 2];
    type Value = Minimum;

    fn new(
        source: [Point; 2], targets: &'a [ClearanceSupport], ledger: &'l ResourceLedger,
        cancel: CancellationToken<'c>,
    ) -> Result<Self> {
        Ok(Self {
            source, bounds: Source::line(source)?, targets, ledger, cancel, profile: None, distance: None,
        })
    }

    // 整个排名中静止性恒定。静止时不使用零标记，连零距一起按同一分母 1 比较。
    fn minimum(&mut self, index: usize) -> Result<Minimum> {
        let target = *self.targets.get(index).ok_or_else(rejected)?;
        let [a,b] = self.source;
        if a == b {
            let xy = [a.x(),a.y()].map(i128::from);
            let kind = check::kind(xy,1,target,self.cancel)?;
            return Ok(At { q: 1, point: Sample { xy,kind }, target });
        }
        let query = Query::from_support(self.source, target, 0)?;
        let mut positions = SegmentNearestPositions::empty(query);
        let best = minimum_nonstationary(
            query, self.bounds, &mut positions, &mut self.profile, &mut self.distance, self.ledger, self.cancel,
        )?;
        Ok(match best {
            Some((q,point)) => At { q,point,target },
            None => Contact,
        })
    }

    fn compare(&mut self, x: Minimum, y: Minimum) -> Result<Ordering> {
        match (x,y) {
            (Contact,Contact) => Ok(Equal),
            (Contact,At { .. }) => Ok(Less),
            (At { .. },Contact) => Ok(Greater),
            (At { q,point:a,target:s },At { q:r,point:b,target:t }) => {
                require(q == r)?;
                foot_coordinate::compare_projections(
                    [a.xy,b.xy],q,[(s,a.kind),(t,b.kind)],
                    || distance::words(&mut self.distance,self.ledger,self.cancel),self.cancel,
                )
            }
        }
    }
}

// 非静止路径，零阈值。接触时直接返回 None，不选择交集中的任意一个点。
fn minimum_nonstationary<'l>(
    query: Query, bounds: Source, positions: &mut SegmentNearestPositions,
    roots: &mut Option<BudgetedScratch<'l, u32>>, distances: &mut Option<BudgetedScratch<'l, u32>>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<(i128, Sample)>> {
    let profile = match profile::by_bound(bounds, query)? {
        Some(p) => p,
        None => {
            let words = workspace(roots, Exact::words, ledger, cancel)?;
            profile::checked_profile(query, &mut Exact::new(words, cancel), cancel)?
        }
    };
    if entry::contacts(&profile, positions)? { return Ok(None); }
    entry::positive(query, positions, distances, ledger, cancel).map(Some)
}

/// @brief 提取已验最小值的一个参数及对应特征，用于整片固定线宽的净距判号。
/// @pre 非退化直段。根和距离暂存在同一账目内独占。目标支撑与原片在调用内保持不变。
/// @post None 对应中心支撑有交。正距时将首个获胜样本与首分量下界按齐次坐标绑定。
/// @complexity 单片至多十二个零距事件和五个正距候选，无跨片行号。
pub(in crate::segment_profile) fn round_sample<'l>(
    path: [Point; 2], target: ClearanceSupport, roots: &mut Option<BudgetedScratch<'l, u32>>,
    distances: &mut Option<BudgetedScratch<'l, u32>>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<(super::super::ClearancePoint, super::super::ClearanceFootKind)>> {
    use super::super::ClearancePoint;
    use cosmos_region_boundary::segment_profile::Parameter;
    require(path[0] != path[1])?;
    let query = Query::from_support(path, target, 0)?;
    let mut positions = SegmentNearestPositions::empty(query);
    let Some((q, sample)) = minimum_nonstationary(
        query, Source::line(path)?, &mut positions, roots, distances, ledger, cancel,
    )? else { return Ok(None); };
    let t = positions.get(0).ok_or_else(rejected)?.lower();
    let n = t.0.n;
    require(t.0 == Parameter::ratio(n, q) && q > 0 && (0..=q).contains(&n))?;
    // q≤8×10¹⁸，两坐标分子是原端点的非负加权和，绝对值不超过 10⁹q。
    let [a, b] = path.map(|p| [i128::from(p.x()), i128::from(p.y())]);
    require(sample.xy == [0, 1].map(|i| (q - n) * a[i] + n * b[i]))?;
    Ok(Some((ClearancePoint::on_segment(path, t), sample.kind)))
}
