//! 按规范语义组织未经检查的窗口点、边、游走和分量。

use super::{ClipPoint, ClipRational as Q, ClipX};
use crate::RegionComponentKind::{self, Exterior, Interior};

pub struct WindowCounts {
    pub points: usize,
    pub edges: usize,
    pub walks: usize,
    pub components: usize,
}

/// Producer 独占写入的帽暂存槽。默认值仅用于分配后初始化。
pub struct WindowCapSlot {
    pub(super) roots: [ClipX; 2],
    pub(super) peak: Option<ClipPoint>,
    pub(super) source: [usize; 2],
    pub(super) upper: [usize; 2],
    pub(super) left_point: usize,
}

impl Default for WindowCapSlot {
    fn default() -> Self {
        Self { roots: [ClipX::rational(Q::ZERO); 2], peak: None, source: [usize::MAX; 2], upper: [usize::MAX; 2], left_point: 0 }
    }
}

impl WindowCapSlot {
    pub(super) fn upper_count(&self) -> usize { 1 + usize::from(self.peak.is_some()) }
}

/// 候选只借本次调用暂存，输入载体保留原输入槽号和原稳定边号。
pub struct WindowCandidate<'a> {
    pub(super) caps: &'a [WindowCapSlot],
    pub(super) order: &'a [usize],
    pub(super) cut: Q,
    pub(super) rectangle_input: usize,
    pub(super) chord_source: usize,
}

pub struct WindowEdgeRecord {
    pub endpoints: [usize; 2],
    pub walk: usize,
    pub successor: usize,
    pub left_component: usize,
    pub right_component: usize,
    pub carrier_source: [usize; 2],
}

pub struct WindowWalkRecord {
    pub left_component: usize,
    members: [usize; 3],
    count: usize,
}

impl WindowWalkRecord {
    pub fn members(&self) -> &[usize] { &self.members[..self.count] }
}

pub struct WindowComponentRecord {
    pub kind: RegionComponentKind,
    pub members: core::ops::Range<usize>,
}

impl WindowCandidate<'_> {
    /// 字典序点记录。严格位于各帽基底投影内，帽内按左根、峰、右根递增。
    pub fn points(&self) -> impl Iterator<Item = [ClipX; 2]> + '_ {
        self.caps.iter().rev().flat_map(|cap| {
            let cut = ClipX::rational(self.cut);
            [Some([cap.roots[0], cut]), cap.peak.map(|p| p.map(ClipX::rational)), Some([cap.roots[1], cut])]
                .into_iter().flatten()
        })
    }

    /// 稳定边序先排左到右的水平弦，然后继承上边的源稳定序。读取单条记录为 O(1)。
    pub fn edge(&self, id: usize) -> Option<WindowEdgeRecord> {
        let walks = self.caps.len();
        let (walk, endpoints, successor, carrier_source) = if id < walks {
            let cap = self.cap(id)?;
            (id, [cap.left_point, cap.left_point + cap.upper_count()], cap.upper[0], [self.rectangle_input, self.chord_source])
        } else {
            let slot = *self.order.get(id - walks)?;
            let cap = self.caps.get(slot / 2)?;
            let walk = walks - 1 - slot / 2;
            let side = slot % 2;
            let left = cap.left_point;
            let (endpoints, successor) = match (side, cap.peak) {
                (0, Some(_)) => ([left + 2, left + 1], cap.upper[1]),
                _ => ([left + 1, left], walk),
            };
            (walk, endpoints, successor, [1 - self.rectangle_input, cap.source[side]])
        };
        Some(WindowEdgeRecord { endpoints, walk, successor, left_component: walk + 1, right_component: 0, carrier_source })
    }

    /// 每个游走从最小边键即该帽的弦出发，内部在左。
    pub fn walk(&self, id: usize) -> Option<WindowWalkRecord> {
        let cap = self.cap(id)?;
        Some(WindowWalkRecord { left_component: id + 1, members: [id, cap.upper[0], cap.upper[1]], count: 1 + cap.upper_count() })
    }

    /// 外部右邻全部规范边，内部按各自唯一游走的键排序。
    pub fn component(&self, id: usize) -> Option<WindowComponentRecord> {
        if id > self.caps.len() { return None; }
        let (kind, members) = if id == 0 { (Exterior, 0..self.caps.len() + self.order.len()) } else { (Interior, id - 1..id) };
        Some(WindowComponentRecord { kind, members })
    }

    fn cap(&self, walk: usize) -> Option<&WindowCapSlot> {
        self.caps.get(self.caps.len().checked_sub(walk.checked_add(1)?)?)
    }
}
