use super::contour_closure::ContourClosure;
use crate::PrimitiveFragment;

/// 同一坐标合同内的一条非空轮廓。片段依遍历次序给出，两端点为起点、终点。
/// 相邻端点须精确相同；闭合时还须核末尾到首端，开放时不存在该隐含连接。
pub struct ContourInput<'a, 'n, 'd> {
    pub fragments: &'a [PrimitiveFragment<'a, 'n, 'd>],
    pub closure: ContourClosure,
}

/// 提交的片段对。索引按轮廓次序和轮廓内片段次序展平，从零开始。
/// 自配对无效。重复、反序的提交允许，几何及原始来源均只登记一次。
pub type EventCandidatePair = [usize; 2];

pub(super) fn is_arc(fragment: PrimitiveFragment<'_, '_, '_>) -> bool {
    matches!(fragment, PrimitiveFragment::Arc { .. })
}
