//! 在真实闭片段上分别求候选，按平方距离精确择一并持有两侧实点。
mod candidates;
mod exact_location;
mod offset;
mod overlap;
mod result;
mod spatial;
mod source;
mod witness;

use super::{geometry::{Geometry, Point, source_point}, numbers::{Numbers, Value}};
use crate::error::{capacity_error, observe, rejected};
use cosmos_foundation::{CancellationState, CancellationToken, Result};
use cosmos_runtime::{PreparedResult, ResourceLedger};
use core::{cmp::Ordering, mem::size_of};
pub use result::{DistanceNm, PublishedNearestPoints};
pub use offset::{OffsetDistanceNm, OffsetDistanceOperands, OffsetNearestCoordinate, OffsetSquaredDistance,
    PublishedOffsetNearestPoints, nearest_offset_published_points, nearest_offset_with_resident_control};
pub use source::DistanceSource;

/// 普通量测在准入时重计的借用，与候选计算使用相同的源几何和幅值并集。
pub fn ordinary_distance_borrowed_bytes(inputs: [DistanceSource<'_>; 2]) -> Result<u64> {
    source::borrowed(inputs)
}
pub(super) use spatial::{Bounds, Tree, visit_pairs};

#[derive(Clone, Copy)]
struct Pair {
    squared: Value,
    points: [Point; 2],
}

struct Search<'l, 'c> {
    scratch: Geometry<'l, 'c>,
    best: Numbers<'l>,
    pair: Option<Pair>,
    common: bool,
    leaf: [usize; 2],
    witness: [usize; 2],
}

impl<'l, 'c> Search<'l, 'c> {
    fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        Ok(Self { scratch: Geometry::new(ledger, cancel)?, best: Numbers::new(ledger)?, pair: None,
            common: false, leaf: [0; 2], witness: [0; 2] })
    }

    /// 只保留当前最优的冻结值。各候选局部数值与指向原输入的借用可以随后全部回收。
    fn consider(&mut self, pair: Pair) -> Result<()> {
        let Geometry { numbers, eval, .. } = &mut self.scratch;
        if let Some(best) = self.pair {
            let order = match pair.squared.separates(best.squared) {
                Some(order) => order,
                None => eval.compare_views(numbers.get(pair.squared)?, self.best.get(best.squared)?)?,
            };
            if order != Ordering::Less { return Ok(()); }
        }
        let mut out = Numbers::new(eval.ledger)?;
        let mut copy = |value| out.copy(numbers, value, eval.cancel);
        let [[x, y], [u, v]] = pair.points;
        self.pair = Some(Pair { squared: copy(pair.squared)?, points: [[copy(x)?, copy(y)?], [copy(u)?, copy(v)?]] });
        self.best = out;
        self.witness = self.leaf;
        Ok(())
    }

    fn reset(&mut self) -> Result<()> {
        self.scratch.numbers = Numbers::new(self.scratch.eval.ledger)?;
        Ok(())
    }

    fn finish(self) -> Result<PreparedResult<'l, u32>> {
        result::prepare(&self.best, self.pair.ok_or_else(rejected)?, self.scratch.eval.ledger, self.scratch.eval.cancel)
    }
}

/// @brief 对合法整纳米点、普通闭一维支撑和闭材料求精确平方距离与有序见证。
/// @pre 普通精确点的两轴在同一有理域或二次域内，借用不越过本调用。
/// @post 非空结果持有纳米坐标与平方纳米距离，输入释放后仍可读取。
/// @note 并列只返回一个真实点对。空操作数返回 `None`，资源、容量、取消均单独报错。
/// @thread_safety 输入只读。一次量测独占暂存，移交前观察取消。
pub fn nearest_published_points(
    left: DistanceSource<'_>, right: DistanceSource<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Option<PublishedNearestPoints>> {
    nearest_in([left, right], cancel, outer, 0)
}

fn nearest_in(
    sources: [DistanceSource<'_>; 2], cancel: CancellationToken<'_>, outer: u64, extra: u64,
) -> Result<Option<PublishedNearestPoints>> {
    observe(cancel)?;
    if sources.into_iter().any(DistanceSource::is_empty) { return Ok(None); }
    let controls = super::controls()?.checked_add(outer).and_then(|n| n.checked_add(size_of::<(
        [Search<'_, '_>; 2], [DistanceSource<'_>; 8], [Pair; 6], [usize; 192], CancellationState,
        [cosmos_intersection::QuadraticInputLimbs<'_>; 8], [[usize; 2]; 17],
        [Geometry<'_, '_>; 2], [Numbers<'_>; 2], [Point; 10],
    )>() as u64)).ok_or_else(capacity_error)?;
    let intersection = overlap::find(sources, controls.checked_add(extra).ok_or_else(capacity_error)?, cancel)?;
    let borrowed = source::borrowed(sources)?.checked_add(intersection.borrowed_bytes()?)
        .and_then(|n| n.checked_add(extra)).ok_or_else(capacity_error)?;
    let limit = super::WORKING_SET_LIMIT;
    let ledger = ResourceLedger::new(borrowed, controls, limit, limit)?;
    let prepared = intersection.point().and_then(|common| prepare(sources, common, &ledger, cancel));
    drop(intersection);
    let output = prepared.and_then(|prepared| {
        observe(cancel)?;
        prepared.finish_for_return().map(PublishedNearestPoints).map_err(|(error, _)| error)
    });
    if output.is_err() { ledger.seal()?; }
    output.map(Some)
}

fn prepare<'l>(
    sources: [DistanceSource<'_>; 2], common: Option<[cosmos_intersection::QuadraticInputLimbs<'_>; 2]>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u32>> {
    let mut search = Search::new(ledger, cancel)?;
    if let Some(common) = common {
        let g = &mut search.scratch;
        let p = source_point(common, &mut g.numbers, &mut g.eval)?;
        let squared = g.integer(0)?;
        search.consider(Pair { squared, points: [p; 2] })?;
    } else if let Some(common) = exact_location::contained(sources, ledger, cancel)? {
        let g = &mut search.scratch;
        let p = source::import_point(g, common)?;
        let squared = g.integer(0)?;
        search.consider(Pair { squared, points: [p; 2] })?;
    } else if let [DistanceSource::Point(a), DistanceSource::Point(b)] = sources {
        let g = &mut search.scratch;
        let left = candidates::integer(g, a)?;
        let right = candidates::integer(g, b)?;
        // P0 两轴差至多 2×10⁹，平方和至多 8×10¹⁸，完整保留在 i64 中。
        let x = i64::from(a.x()) - i64::from(b.x());
        let y = i64::from(a.y()) - i64::from(b.y());
        let squared = g.integer(x * x + y * y)?;
        search.consider(Pair { squared, points: [left, right] })?;
    } else {
        spatial::search(sources, &mut search)?;
        witness::check(sources, &mut search)?;
    }
    search.finish()
}
