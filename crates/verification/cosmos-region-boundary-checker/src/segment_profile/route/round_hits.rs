//! 完整圆端走线对异宽闭支撑的净距比较。

use super::{RouteDomain, RoutePiece, RouteRoundClearanceHits, collect, pad_hits};
use crate::error::{cancel_at, capacity_error, observe_at};
use crate::segment_profile::{
    ClearanceFootKind, ClearancePoint, ClearanceSupport, RoundClearanceTarget,
    circular_nearest::{self, CircularSource}, map::{distance, feet}, nearest,
};
use core::{cmp::Ordering, mem::size_of};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 只按原号交付全程材料净距关系。调用者按值控制已经计入 outer。
/// @pre 两份不可变切片在结果存续期间有效。所有几何及原路径接续在本次调用中核验。
/// @post 仅在闭盒完整性、单片最小值和逐号冻结表均核验后交付，失败不交付前缀。
/// @complexity 每个闭盒候选做一次定域几何查询，数值暂存调用内独占。
pub fn publish_route_round_clearance_hits<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, width_nm: u32, targets: &'a [RoundClearanceTarget],
    cancel: CancellationToken<'_>, outer: u64,
) -> Result<RouteRoundClearanceHits<'a>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = pad_hits::ledger_for(pieces, targets, controls(outer)?, cancel)?;
    pad_hits::run(pieces, domain, width_nm, targets, &ledger, cancel, || {})
}

pub(in crate::segment_profile) fn controls(outer: u64) -> Result<u64> {
    // 原筛查已计入直段、弧图、距离和足点的控制。两类最近位置局部操作互斥。
    // 可能同时持有三份暂存，其各自所有者随 Scratch 计入，载荷按实际申请分别计费。
    let local = size_of::<(
        [Result<Option<(ClearancePoint, ClearanceFootKind)>>; 8],
        [Result<BudgetedScratch<'_, u32>>; 6], [CircularSource; 8],
        [i128; 36], [usize; 56], [CancellationToken<'_>; 8],
    )>() as u64;
    let sample = nearest::sample_controls().max(circular_nearest::sample_controls());
    outer.checked_add(local).and_then(|n| n.checked_add(sample)).ok_or_else(capacity_error)
}

/// 只复用存储，每个闭片对都从原始参数和几何重新建值。
pub(in crate::segment_profile) struct Scratch<'l, 'c> {
    roots: Option<BudgetedScratch<'l, u32>>,
    distances: Option<BudgetedScratch<'l, u32>>,
    circle: circular_nearest::Scratch<'l, 'c>,
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'c>,
}

impl<'l, 'c> Scratch<'l, 'c> {
    pub(in crate::segment_profile) fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Self {
        Self { roots: None, distances: None, circle: circular_nearest::Scratch::new(ledger, cancel), ledger, cancel }
    }

    /// @brief 比较两个非空闭支撑缓冲的净距与阈值。两侧固定宽度使净距随中心距离单调不减。
    /// @pre 非零直径和合法支撑均已验证，阈值直接取自原号，不能使用建盒时的上整值。
    /// @post 接触与覆盖净距为零。正中心距离读取同一原片位置及其已验类别。
    /// @complexity 单片至多四张圆图或一份直段分段，独占工作区，不保留局部行号。
    pub(in crate::segment_profile) fn compare(
        &mut self, piece: RoutePiece, width: u32, target: RoundClearanceTarget,
    ) -> Result<Ordering> {
        let support = target.support;
        let widths = [width, target.diameter_nm];
        let limit = target.threshold_nm;
        if let ClearanceSupport::Point(center) = support {
            return self.at_point(center, collect::support(piece), widths, limit);
        }
        let sample = match piece {
            RoutePiece::Line([a, b]) if a == b => return self.at_point(a, support, widths, limit),
            RoutePiece::Line(path) => nearest::round_sample(
                path, support, &mut self.roots, &mut self.distances, self.ledger, self.cancel,
            ),
            RoutePiece::Arc(arc) => circular_nearest::round_sample(
                CircularSource::Arc(arc), support, &mut self.circle, self.cancel,
            ),
            RoutePiece::Circle(path) => circular_nearest::round_sample(
                CircularSource::Traversal(path), support, &mut self.circle, self.cancel,
            ),
        }.map_err(cancel_at(ErrorStage::CandidateValidation))?;
        let stage = ErrorStage::CandidateValidation;
        observe_at(self.cancel, stage)?;
        let Some((point, kind)) = sample else {
            // 已在零阈值分段上核实两支撑有公共点。
            return Ok(0u64.cmp(&limit));
        };
        distance::sample_order(
            point, (support, kind), widths, limit, &mut self.distances, self.ledger, self.cancel,
        ).map_err(cancel_at(stage))
    }

    fn at_point(
        &mut self, center: Point, support: ClearanceSupport, widths: [u32; 2], limit: u64,
    ) -> Result<Ordering> {
        let mut sign = |o: [i32; 2], direction: [i64; 2]| {
            // P0 坐标差及方向分量绝对值均至多 2×10⁹。
            let x = i128::from(center.x()) - i128::from(o[0]);
            let y = i128::from(center.y()) - i128::from(o[1]);
            Ok((x * i128::from(direction[0]) + y * i128::from(direction[1])).cmp(&0))
        };
        let kind = feet::verified_kind(support, &mut sign, self.cancel)?;
        let stage = ErrorStage::CandidateValidation;
        observe_at(self.cancel, stage)?;
        distance::pad_order(
            center, (support, kind), widths, limit, &mut self.distances, self.ledger, self.cancel,
        ).map_err(cancel_at(stage))
    }
}
