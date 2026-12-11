use super::point::EventPointSlot;
pub(super) use super::{point_position::PointPosition, source_direction::SourceDirection};

/// 本次调用的独占、完整初始化存储。控制槽由 Default 初始化，order 与幅值用零即可。
/// 生命周期随输入和本次构造幅值。点槽直接保存该批幅值的借用，最后读取后才可结束幅值。
/// 工作区和切分暂存在调用结束后立即可重借；结果槽只经成功的结果对象读取。
pub struct EventMergeStorage<'b, 'w, 'o, 'a, 'n, 'd> {
    pub sources: &'b mut [EventSource],
    pub points: &'b mut [EventPointSlot<'o, 'a, 'n, 'd>],
    pub order: &'b mut [usize],
    pub cuts: &'w mut [EventCutSlot],
    pub edges: &'b mut [EventEdge],
    pub point_sources: &'b mut [PointCoverageSlot],
    pub edge_sources: &'b mut [EdgeCoverageSlot],
    pub workspace: &'w mut [u32],
    pub pair_amplitudes: &'o mut [u32],
}

/// 原始出现及同轮廓有向邻接。公开读取在成功结果上提供；此类型同时用作预备槽。
#[derive(Clone, Copy, Default)]
pub struct EventSource {
    pub(super) contour: usize,
    pub(super) fragment: usize,
    pub(super) previous: Option<usize>,
    pub(super) next: Option<usize>,
    pub(super) carrier: usize,
    pub(super) cuts: [usize; 2],
    pub(super) endpoints: [usize; 2],
    pub(super) direction: SourceDirection,
}

/// 载体观察的私有定长索引槽。切分时由载体内相邻秩产生开区间。
#[derive(Clone, Copy, Default)]
pub struct EventCutSlot {
    pub(super) carrier: usize,
    pub(super) point: usize,
    pub(super) next: Option<usize>,
    pub(super) edge: Option<usize>,
}

/// 一条几何开边的只读描述槽。索引都仅在本次成功结果中有效。
#[derive(Clone, Copy, Default)]
pub struct EventEdge {
    pub(super) carrier: usize,
    pub(super) endpoints: [usize; 2],
    pub(super) head: Option<usize>,
}

#[derive(Clone, Copy, Default)]
pub struct PointCoverageSlot {
    pub(super) source: usize,
    pub(super) position: PointPosition,
    pub(super) next: Option<usize>,
}

#[derive(Clone, Copy, Default)]
pub struct EdgeCoverageSlot {
    pub(super) source: usize,
    pub(super) next: Option<usize>,
}
