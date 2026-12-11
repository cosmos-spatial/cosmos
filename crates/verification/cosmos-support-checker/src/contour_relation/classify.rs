use super::{
    capacity::ContourRelationCapacity,
    incidence::outgoing_direction,
    payload::Relation,
    result::{ContourRelationReport, OriginalFragmentPosition},
    visits::Visit,
};
use crate::{
    check::ExactNumbers,
    error::{observe, overflow, rejected, require},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{CanonicalCarrier, EventMerge, SourceDirection, SupportPredicates};
use core::cmp::Ordering::Less;

pub(super) struct PointClassifier<'w, 'c> {
    numbers: ExactNumbers<'w, 'c>,
    affine: &'w mut [u32],
}

impl<'w, 'c> PointClassifier<'w, 'c> {
    pub(super) fn new(
        capacity: &'c ContourRelationCapacity,
        workspace: &'w mut [u32],
        cancel: CancellationToken<'c>,
    ) -> Result<Self> {
        let workspace = workspace.get_mut(..capacity.workspace_layout().capacity())
            .ok_or_else(overflow)?;
        let (comparison, workspace) = workspace.split_at_mut(capacity.compare.amplitude_layout().capacity());
        let affine = &mut workspace[..capacity.affine];
        Ok(Self {
            numbers: ExactNumbers {
                predicates: SupportPredicates::new(comparison, &capacity.compare, cancel)?,
                cancel,
            },
            affine,
        })
    }

    /// @brief 识别已恢复的同顶点不同经过之间的一处实际关系。
    /// @pre 两次经过各自从本顶点的同批已核边端和原始邻接恢复。
    /// @post 共享半边给出非零重叠；孤立交汇按四分支交替或适用的退化规则判定。
    /// @complexity 固定次方向/半边判断与精确比较，时间 O(L³)，独占暂存 O(L) 位。
    /// @note 同载体同向的两个实际局部分支必共用一个原子边端。不同半边的真实
    /// 环序由共点切向和有向曲率给出，圆弧和无理点保持解析精确语义。
    pub(super) fn at(
        &mut self,
        events: &EventMerge<'_, '_, '_, '_, '_>,
        vertex: usize,
        [first, second]: [Visit; 2],
    ) -> Result<ContourRelationReport> {
        observe(self.numbers.cancel)?;
        require(first.key != second.key)?;
        for a in first.branches() {
            for b in second.branches() {
                if a.half == b.half {
                    return overlap(events, a.source, b.source);
                }
            }
        }
        let passages = [first.key.describe(events)?, second.key.describe(events)?];
        match (first.incoming, first.outgoing, second.incoming, second.outgoing) {
            (Some(a), Some(b), Some(c), Some(d)) if a.half != b.half && c.half != d.half => {
                if self.alternates(events, vertex, [a.half, b.half], [c.half, d.half])? {
                    return Ok(ContourRelationReport(Relation::Crossing(passages)));
                }
            }
            // 真正开放端或原路折返与另一经过的孤立点交。
            _ => {}
        }
        Ok(ContourRelationReport(Relation::Contact(passages)))
    }

    fn alternates(
        &mut self,
        events: &EventMerge<'_, '_, '_, '_, '_>,
        vertex: usize,
        [mut a, mut b]: [usize; 2],
        [c, d]: [usize; 2],
    ) -> Result<bool> {
        let point = events.point(vertex).ok_or_else(rejected)?;
        let point = self.numbers.predicates.refined_point_view(&point)?;
        let point = point.point();
        let germ = |half: usize| -> Result<(CanonicalCarrier<'_, '_, '_>, SourceDirection)> {
            let edge = events.edge(half / 2).ok_or_else(rejected)?;
            let fragment = events.source_fragment(edge.carrier_source()).ok_or_else(rejected)?;
            Ok((fragment.into(), outgoing_direction(half)))
        };
        let mut less = |left, right| -> Result<bool> {
            let order = self.numbers.predicates.germs(point, germ(left)?, germ(right)?, self.affine)?;
            require(order != core::cmp::Ordering::Equal)?;
            Ok(order == Less)
        };
        if !less(a, b)? {
            core::mem::swap(&mut a, &mut b);
        }
        // B 的两侧恰有一侧落在 A 的线性开区间 (a,b)，等价于真实环上的交替。
        let mut between = |half| -> Result<bool> { Ok(less(a, half)? && less(half, b)?) };
        Ok(between(c)? != between(d)?)
    }
}

/// 两个来源已由同一实际非零开边的已核覆盖记录取得。
pub(super) fn overlap(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    first: usize,
    second: usize,
) -> Result<ContourRelationReport> {
    require(first != second)?;
    Ok(ContourRelationReport(Relation::Overlap([
        OriginalFragmentPosition::from_source(events, first)?,
        OriginalFragmentPosition::from_source(events, second)?,
    ])))
}
