use crate::{
    error::{observe, rejected, require},
    payload::Payload,
};
use cosmos_foundation::Result;
use cosmos_intersection::{CanonicalCarrier, FragmentIntersectionPoint, PointInput, try_sort};
use core::cmp::Ordering::{Equal, Greater, Less};
use super::{Numbers, input::{pack, unpack}};

/// 从冻结边端派生的同批索引，按必要点编号及真实载体排序。
pub(super) struct Endpoints<'a, 'w> {
    data: Payload<'a>,
    order: &'w [u64],
}

impl<'a, 'w> Endpoints<'a, 'w> {
    /// @brief 核对无孤立顶点以及每个同载体二度顶点都是完整圆锚点。
    /// @pre 同载体开间互斥；随后以完整异载体相交对排除穿过已有边端的未切边。
    /// @complexity V 个点、E 条边，O(V + E log(E+1) L³) 时间及 O(E) 独占索引槽。
    pub fn new(
        data: Payload<'a>,
        order: &'w mut [u64],
        anchors: &[u64],
        numbers: &mut Numbers<'_, '_>,
    ) -> Result<Self> {
        for (edge, slots) in order.chunks_exact_mut(2).enumerate() {
            observe(numbers.cancel)?;
            let [l, r] = data.edge(edge)?.endpoints;
            slots.copy_from_slice(&[pack(l, edge)?, pack(r, edge)?]);
        }
        try_sort(order, |&l, &r| {
            observe(numbers.cancel)?;
            let (lp, le) = unpack(l);
            let (rp, re) = unpack(r);
            if lp != rp { return Ok(lp.cmp(&rp)); }
            let left = numbers.carrier(data.edge(le)?.carrier)?;
            let right = numbers.carrier(data.edge(re)?.carrier)?;
            numbers.predicates.carriers(left.view(), right.view())
        })?;
        let mut remaining = &*order;
        for (rank, &anchor) in anchors.iter().enumerate() {
            observe(numbers.cancel)?;
            let mut length = 0;
            for &entry in remaining {
                observe(numbers.cancel)?;
                if unpack(entry).0 != rank { break; }
                length += 1;
            }
            require(length != 0)?;
            let (group, tail) = remaining.split_at(length);
            if let [l, r] = group {
                let left = numbers.carrier(data.edge(unpack(*l).1)?.carrier)?;
                let right = numbers.carrier(data.edge(unpack(*r).1)?.carrier)?;
                require(anchor != 0 || numbers.predicates.carriers(left.view(), right.view())? != Equal)?;
            }
            remaining = tail;
        }
        require(remaining.is_empty())?;
        Ok(Self { data, order })
    }

    /// 精确等点允许来自不同表达式或不同二次域，按候选顶点全序二分。
    pub fn find_point(&self, point: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>, numbers: &mut Numbers<'_, '_>) -> Result<usize> {
        let mut lower = 0;
        let mut upper = self.data.shape.points;
        while lower < upper {
            observe(numbers.cancel)?;
            let index = lower + (upper - lower) / 2;
            let stored = numbers.scalars(self.data.point(index)?)?;
            let [x, y] = numbers.quadratics(&stored)?;
            let stored = FragmentIntersectionPoint::Input(PointInput { x: &x, y: &y });
            match numbers.predicates.refined_points(&stored, point)? {
                Less => lower = index + 1,
                Greater => upper = index,
                Equal => return Ok(index),
            }
        }
        Err(rejected())
    }

    /// 已有顶点还须是指定真实载体的边端，避免仅靠异载体的边端掩盖穿越。
    pub fn require_carrier(
        &self,
        rank: usize,
        carrier: CanonicalCarrier<'_, '_, '_>,
        numbers: &mut Numbers<'_, '_>,
    ) -> Result<()> {
        let mut lower = 0;
        let mut upper = self.order.len();
        while lower < upper {
            observe(numbers.cancel)?;
            let index = lower + (upper - lower) / 2;
            let (point, edge) = unpack(self.order[index]);
            let order = if point == rank {
                let stored = numbers.carrier(self.data.edge(edge)?.carrier)?;
                numbers.predicates.carriers(stored.view(), carrier)?
            } else {
                point.cmp(&rank)
            };
            match order {
                Less => lower = index + 1,
                Greater => upper = index,
                Equal => return Ok(()),
            }
        }
        Err(rejected())
    }
}
