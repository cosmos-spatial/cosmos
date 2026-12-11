use super::{ClipPoint, ClipRational as Q, WindowCarrier};
use cosmos_foundation::{CancellationToken, Result};

pub struct WindowInputCounts {
    pub points: usize,
    pub edges: usize,
    pub walks: usize,
    pub components: usize,
    pub first_walk_edges: usize,
}

pub struct WindowInputEdge {
    pub endpoints: [usize; 2],
    pub carrier: WindowCarrier,
}

/// @brief 只读窄域视图，供 Producer 从已有规范、有向区域生成窗口候选。
/// @pre 各记录编号来自同一个不可变区域。游走按源顺序访问，稳定点和边编号沿用源目录。
/// @note 超过窄域的点返回 None，超出定宽的载体保留其几何类型。
/// 返回值不带 Checker 权限，不用于签发候选。
pub trait WindowRegionView {
    fn counts(&self) -> WindowInputCounts;
    fn walk_edge(&self, position: usize) -> Result<usize>;
    fn point(&self, index: usize) -> Result<Option<ClipPoint>>;
    fn edge(&self, index: usize) -> Result<WindowInputEdge>;
}

#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub left: Q,
    pub right: Q,
    pub cut: Q,
    pub top: Q,
}

impl Bounds {
    pub fn contains(self, [x, y]: ClipPoint) -> bool {
        self.left < x && x < self.right && y < self.top && y != self.cut
    }
}

pub(super) fn simple(region: &impl WindowRegionView) -> bool {
    let c = region.counts();
    c.walks == 1 && c.components == 2 && c.points == c.edges && c.first_walk_edges == c.edges && u32::try_from(c.edges).is_ok()
}

pub(super) fn low_start(region: &impl WindowRegionView, cut: Q, cancel: CancellationToken<'_>) -> Result<Option<usize>> {
    for position in 0..region.counts().first_walk_edges {
        crate::storage::observe(cancel)?;
        let edge = region.edge(region.walk_edge(position)?)?;
        let Some(p) = region.point(edge.endpoints[0])? else { return Ok(None); };
        if p[1] < cut { return Ok(Some(position)); }
    }
    Ok(None)
}

pub(super) fn rectangle(region: &impl WindowRegionView) -> Result<Option<(Bounds, usize)>> {
    if region.counts().edges != 4 || !simple(region) { return Ok(None); }
    let corners = [region.point(0)?, region.point(1)?, region.point(2)?, region.point(3)?];
    let [Some([left, cut]), Some(top_left), Some(bottom_right), Some([right, top])] = corners else { return Ok(None); };
    if !(left < right && cut < top && top_left == [left, top] && bottom_right == [right, cut]) { return Ok(None); }
    let mut chord = None;
    for position in 0..4 {
        let id = region.walk_edge(position)?;
        let WindowInputEdge { endpoints, carrier: WindowCarrier::Segment { .. } } = region.edge(id)? else { return Ok(None); };
        match endpoints {
            [0, 2] => chord = Some(id),
            [2, 3] | [3, 1] | [1, 0] => {},
            _ => return Ok(None),
        }
    }
    Ok(chord.map(|chord| (Bounds { left, right, cut, top }, chord)))
}
