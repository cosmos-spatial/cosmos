use crate::ArcDirection;
use core::ops::Range;

/// 量化后的绘图参数。端点保存在边所引用的网格点记录中。
#[derive(Clone, Copy)]
pub enum GridCurve {
    Segment,
    Arc {
        center: [i64; 2],
        radius: i64,
        direction: ArcDirection,
        /// 仅在源记录本身代表一条完整圆时为真。源的多弧整圆仍由多条弧组成。
        full_circle: bool,
        /// 正半径且两个量化端点都在所给格圆上。
        circle_compatible: bool,
    },
}

/// 普通 Region 在真实有向边两侧的原分量编号。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GridRegionSide {
    pub left: usize,
    pub right: usize,
}

/// 导出边的编号与输入边或边界片段编号一致。
#[derive(Clone)]
pub struct GridEdge {
    pub endpoints: [usize; 2],
    pub curve: GridCurve,
    /// 两个不同的真端点落入同一格，真实非零边无法用该端点对绘制。
    pub collapsed: bool,
    pub walk: Option<usize>,
    pub successor: Option<usize>,
    pub region_side: Option<GridRegionSide>,
    pub wire_subintervals: Range<usize>,
}

impl GridEdge {
    /// 塌缩或圆参数不相容时，消费者可按边号回到按需精确几何绘制。
    pub fn requires_exact_drawing(&self) -> bool {
        self.collapsed || matches!(self.curve, GridCurve::Arc { circle_compatible: false, .. })
    }
}

/// WireSet 中某条规范边的一段有向来源。子区间序号和范围均保留。
#[derive(Clone, Debug)]
pub struct GridWireSubinterval {
    pub edge: usize,
    pub subinterval: usize,
    pub endpoints: [usize; 2],
    pub claims: Range<usize>,
}
