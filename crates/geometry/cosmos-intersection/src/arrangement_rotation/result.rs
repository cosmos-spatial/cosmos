use crate::{CompleteEventMerge, EdgeSources, EventMerge, SourceDirection};

/// 同一完整事件批的局部嵌入。以事件点作 CSR 行，每条半边恰在起点的出边行出现一次。
/// 反向由同一开边的两个编号互换，后继是同域半边置换。全部编号仅在本视图中有效。
pub struct ArrangementRotation<'s, 'a, 'n, 'd> {
    pub(crate) complete: &'s CompleteEventMerge<'s, 's, 'a, 'n, 'd>,
    // 同批原载体与权威点的位宽上界，未包含环序仿射运算的放大。
    pub(crate) geometry_bits: u64,
    pub(super) vertex_offsets: &'s [usize],
    pub(super) outgoing: &'s [usize],
    pub(super) left_next: &'s [usize],
}

impl<'s, 'a, 'n, 'd> ArrangementRotation<'s, 'a, 'n, 'd> {
    /// 原精确点、原子边及原轮廓出现的同批数据。
    pub fn events(&self) -> &'s EventMerge<'s, 's, 'a, 'n, 'd> {
        self.complete.events()
    }

    pub fn half_edge_count(&self) -> usize {
        self.left_next.len()
    }

    /// 逆时针出边环，一项对应一个半边编号。线性起点按切线方向分组约定。
    /// 正 x 同切线组内仍按曲率递增，实际小圆从正 x 读出的序列可能循环移位。
    /// O(1)，越界返回 None。
    pub fn outgoing(&self, vertex: usize) -> Option<&'s [usize]> {
        let &start = self.vertex_offsets.get(vertex)?;
        let &end = self.vertex_offsets.get(vertex + 1)?;
        self.outgoing.get(start..end)
    }

    /// 读取有向两端、反向与左侧后继。端点编号属于原事件批。O(1)。
    pub fn half_edge(&self, index: usize) -> Option<HalfEdgeView> {
        let &left_next = self.left_next.get(index)?;
        let event_edge = index / 2;
        let mut endpoints = self.events().edge(event_edge)?.endpoints();
        let direction = if index % 2 == 0 {
            SourceDirection::Forward
        } else {
            endpoints.swap(0, 1);
            SourceDirection::Reverse
        };
        Some(HalfEdgeView {
            endpoints,
            event_edge,
            direction,
            twin: index ^ 1,
            left_next,
        })
    }

    /// 读取原轮廓经过，方向相对于所选半边。每个原出现保持独立，次序沿原事件链。
    /// O(1) 建立迭代器，每次迭代 O(1)。
    pub fn sources(&self, index: usize) -> Option<impl Iterator<Item = (usize, SourceDirection)> + 's> {
        let half = self.half_edge(index)?;
        let sources: EdgeSources<'s> = self.events().edge_sources(half.event_edge)?;
        Some(sources.map(move |(source, direction)| {
            let relative = if direction == half.direction {
                SourceDirection::Forward
            } else {
                SourceDirection::Reverse
            };
            (source, relative)
        }))
    }

    /// 从任意同域半边沿左侧后继读取一条闭合轨道，起点仅输出一次。
    /// 只借后继列，每步 O(1)，总步数不超过半边数。桥两侧可出现在同一轨道中。
    pub fn boundary_cycle(&self, start: usize) -> Option<BoundaryCycle<'s>> {
        BoundaryCycle::new(self.left_next, start)
    }
}

/// 局部嵌入内的一条有向半边。参考正向为直线点字典序或圆弧逆时针方向。
pub struct HalfEdgeView {
    pub endpoints: [usize; 2],
    pub event_edge: usize,
    pub direction: SourceDirection,
    pub twin: usize,
    pub left_next: usize,
}

/// 保持左侧的半边边界周期，允许重复顶点。
pub struct BoundaryCycle<'s> {
    left_next: &'s [usize],
    start: usize,
    current: Option<usize>,
}

impl<'s> BoundaryCycle<'s> {
    pub(crate) fn new(left_next: &'s [usize], start: usize) -> Option<Self> {
        left_next.get(start)?;
        Some(Self { left_next, start, current: Some(start) })
    }
}

impl Iterator for BoundaryCycle<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        let current = self.current?;
        let next = self.left_next[current];
        self.current = (next != self.start).then_some(next);
        Some(current)
    }
}
