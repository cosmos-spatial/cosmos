use super::original::Original;
use crate::{
    check::{
        ExactNumbers,
        input::{pack, unpack},
    },
    error::{observe, rejected, require},
};
use cosmos_foundation::Result;
use cosmos_intersection::{CanonicalCarrier, EventMerge, FragmentIntersectionPoint, try_sort};
use core::{cmp::Ordering::{Equal, Greater, Less}, mem::size_of};

/// 实际候选边端按精确顶点及几何载体索引；表含全部边的两个端点。
pub(super) struct Incidences<'r, 'w, 'b, 'o, 'a, 'n, 'd> {
    events: &'r EventMerge<'b, 'o, 'a, 'n, 'd>,
    order: &'w [u64],
}

/// 原有索引、点序和谓词费用由共用控制覆盖。建表时的相邻来源及两个载体描述，
/// 与区间核验期间延长的入射借用生命周期互斥，取两段新增控制的较大值。
pub(super) fn additional_control_bytes() -> usize {
    size_of::<([usize; 2], [CanonicalCarrier<'_, '_, '_>; 2])>()
        .max(size_of::<Incidences<'_, '_, '_, '_, '_, '_, '_>>())
}

impl<'r, 'w, 'b, 'o, 'a, 'n, 'd> Incidences<'r, 'w, 'b, 'o, 'a, 'n, 'd> {
    /// @brief 核对事件点严格有序且均有入射，并按实际顶点和精确载体分组核对从属。
    /// @pre 原始出现及映射已验真，`order` 恰有每条实际边的两个独占槽。
    /// @post 全部 2E 行按顶点与精确载体有序，完整保留供根回查。其端点已具备区间比较的从属前件。
    /// @complexity E 为原子边数，V 为顶点数，L 为比较位长许可。
    /// 时间 O((E log(E+1)+V)L³)，分组仅扫已有表，额外控制为常数。
    /// @note 无效端点及来源在打包前拒绝。合法同载体的切分保留每条入射，几何比较沿用精确谓词。
    /// @thread_safety 独占入射槽和数值比较区，已确认错误及已观察取消即时原传。
    pub(super) fn new(
        events: &'r EventMerge<'b, 'o, 'a, 'n, 'd>,
        input: &Original<'_, '_, '_, '_, '_>,
        order: &'w mut [u64],
        numbers: &mut ExactNumbers<'_, '_>,
    ) -> Result<Self> {
        for (edge, row) in order.chunks_exact_mut(2).enumerate() {
            observe(numbers.cancel)?;
            let actual = events.edge(edge).ok_or_else(rejected)?;
            let [a, b] = actual.endpoints();
            require(a < events.point_count() && b < events.point_count())?;
            require(actual.carrier_source() < input.len())?;
            row.copy_from_slice(&[pack(a, edge)?, pack(b, edge)?]);
        }
        let this = Self { events, order: &[] };
        try_sort(order, |&l, &r| {
            observe(numbers.cancel)?;
            let (lp, le) = unpack(l);
            let (rp, re) = unpack(r);
            if lp != rp {
                return Ok(lp.cmp(&rp));
            }
            let left = this.source_id(le)?;
            let right = this.source_id(re)?;
            if left == right {
                return Ok(Equal);
            }
            numbers.predicates.carriers(input.get(left)?.into(), input.get(right)?.into())
        })?;
        let mut tails = order.iter().copied().map(unpack).peekable();
        let mut previous = None;
        for vertex in 0..events.point_count() {
            observe(numbers.cancel)?;
            let p = events.point(vertex).ok_or_else(rejected)?;
            if let Some(ref last) = previous {
                require(
                    numbers.predicates.refined_points(last, &p)? == Less,
                )?;
            }
            let (_, edge) = tails.next_if(|&(node, _)| node == vertex).ok_or_else(rejected)?;
            let mut last_source = this.source_id(edge)?;
            require(numbers.predicates.refined_point_membership(&p, input.get(last_source)?.into())?)?;
            while let Some((_, edge)) = tails.next_if(|&(node, _)| node == vertex) {
                observe(numbers.cancel)?;
                let source = this.source_id(edge)?;
                // 同一出现必是同一载体；异出现的相等性以真实输入载体裁决。
                if source != last_source {
                    let carrier = input.get(source)?.into();
                    let last = input.get(last_source)?.into();
                    if numbers.predicates.carriers(last, carrier)? != Equal {
                        require(numbers.predicates.refined_point_membership(&p, carrier)?)?;
                    }
                    last_source = source;
                }
            }
            previous = Some(p);
        }
        require(tails.next().is_none())?;
        Ok(Self { events, order })
    }

    /// 查实际根是否在唯一全局顶点，且两载体各自确实存在该点上的边端。
    pub(super) fn require_pair(
        &self,
        p: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
        carriers: [CanonicalCarrier<'_, '_, '_>; 2],
        input: &Original<'_, '_, '_, '_, '_>,
        numbers: &mut ExactNumbers<'_, '_>,
    ) -> Result<()> {
        let vertex = find(self.events.point_count(), |i| {
            observe(numbers.cancel)?;
            let q = self.events.point(i).ok_or_else(rejected)?;
            numbers.predicates.refined_points(&q, p)
        })?;
        for carrier in carriers {
            find(self.order.len(), |i| {
                observe(numbers.cancel)?;
                let (p, edge) = unpack(self.order[i]);
                if p != vertex {
                    return Ok(p.cmp(&vertex));
                }
                numbers
                    .predicates
                    .carriers(self.carrier(edge, input)?, carrier)
            })?;
        }
        Ok(())
    }

    fn carrier<'i, 'j, 'k>(
        &self,
        edge: usize,
        input: &Original<'_, '_, 'i, 'j, 'k>,
    ) -> Result<CanonicalCarrier<'i, 'j, 'k>> {
        Ok(input.get(self.source_id(edge)?)?.into())
    }

    fn source_id(&self, edge: usize) -> Result<usize> {
        Ok(self.events.edge(edge).ok_or_else(rejected)?.carrier_source())
    }
}

fn find(
    mut end: usize,
    mut relation: impl FnMut(usize) -> Result<core::cmp::Ordering>,
) -> Result<usize> {
    let mut start = 0;
    while start < end {
        let mid = start + (end - start) / 2;
        match relation(mid)? {
            Less => start = mid + 1,
            Greater => end = mid,
            Equal => return Ok(mid),
        }
    }
    Err(rejected())
}
