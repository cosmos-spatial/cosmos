//! 结果只借真实载体和端点，不借调用工作区、容量或输入包装对象。
use crate::{ArcDirection, OverlapComponent, PointInput, RationalCircleInput, RationalLineInput};
use cosmos_foundation::{Error, ErrorCode, Result};

/// 已核实的非零闭线段，端点按 (x,y) 字典序排列。
pub struct OverlapSegment<'a, 'n, 'd> {
    pub(crate) line: RationalLineInput<'a, 'n, 'd>,
    pub(crate) endpoints: [PointInput<'a, 'n, 'd>; 2],
}
impl<'a, 'n, 'd> OverlapSegment<'a, 'n, 'd> {
    /// 借出实际载体；与端点一起唯一确定连续闭支撑，O(1)。
    pub fn line(&self) -> RationalLineInput<'a, 'n, 'd> {
        self.line
    }
    /// 借出两个不同端点，O(1)，不生成数值或延长底层输入寿命。
    pub fn endpoints(&self) -> [PointInput<'a, 'n, 'd>; 2] {
        self.endpoints
    }
}

/// 已核实的最大非零闭弧；允许跨右极值切口，端点按 CCW 支撑解释。
pub struct OverlapArc<'a, 'n, 'd> {
    pub(crate) circle: RationalCircleInput<'a, 'n, 'd>,
    pub(crate) endpoints: [PointInput<'a, 'n, 'd>; 2],
}
impl<'a, 'n, 'd> OverlapArc<'a, 'n, 'd> {
    /// 借出实际圆心和半径平方，O(1)。
    pub fn circle(&self) -> RationalCircleInput<'a, 'n, 'd> {
        self.circle
    }
    /// 从第一端点逆时针首次到达第二端点，包含两端；O(1)。
    pub fn endpoints(&self) -> [PointInput<'a, 'n, 'd>; 2] {
        self.endpoints
    }
    /// 统一输出支撑方向，不保留某一来源的遍历方向；O(1)。
    pub fn direction(&self) -> ArcDirection {
        ArcDirection::Counterclockwise
    }
}

/// 零、一或两个互不相交的最大连通几何分量；库内结果，不授予公共 owner 身份。
/// 原始端点标量及载体必须存活；工作区/容量及输入包装可在返回后立即结束。
pub struct OverlapComponents<'a, 'n, 'd> {
    components: [Option<OverlapComponent<'a, 'n, 'd>>; 2],
}
impl<'a, 'n, 'd> OverlapComponents<'a, 'n, 'd> {
    pub(crate) fn empty() -> Self {
        Self {
            components: [None, None],
        }
    }
    pub(crate) fn push(&mut self, component: OverlapComponent<'a, 'n, 'd>) -> Result<()> {
        for slot in &mut self.components {
            if slot.is_none() {
                *slot = Some(component);
                return Ok(());
            }
        }
        Err(Error::new(ErrorCode::InternalInvariantViolation))
    }
    /// 完成结果的实际分量数，O(1)，只读；不保证枚举次序。
    pub fn len(&self) -> usize {
        self.components.iter().filter(|c| c.is_some()).count()
    }
    /// 是否为空交集，O(1)。
    pub fn is_empty(&self) -> bool {
        self.components[0].is_none()
    }
    /// 读取同一结果状态；越界返回 None，O(1)。
    pub fn get(&self, index: usize) -> Option<&OverlapComponent<'a, 'n, 'd>> {
        self.components.get(index).and_then(Option::as_ref)
    }
}
