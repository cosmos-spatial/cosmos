use crate::ExactPoint;

/// 新增极值槽。只在成功视图中读取，由其相邻两段确定逆时针出边环。
#[derive(Default)]
pub struct ArrangementAnchorSlot<'o> {
    pub(super) point: Option<ExactPoint<'o>>,
    pub(super) outgoing: [usize; 2],
}

/// 子边的两端点沿原子边参考方向排列，同原子边的子边连续存储。
#[derive(Clone, Copy, Default)]
pub struct ArrangementSubedgeSlot {
    pub(super) endpoints: [usize; 2],
    pub(super) atom: usize,
}

/// 单个骨架分量的最左顶点和自身外部周期。编号仅在当前细分内解释。
#[derive(Clone, Copy, Default)]
pub struct ArrangementComponent {
    pub leftmost_vertex: usize,
    pub exterior_cycle: usize,
}

/// 同批分量派生的独占初始化存储。容量计划预检各组布局，外层同时计量全部活存储。
/// 除遍历队列和数值工作区外，各列的已用前缀由成功结果借用。
pub struct ArrangementComponentsStorage<'s, 'o, 'w> {
    pub anchors: &'s mut [ArrangementAnchorSlot<'o>],
    pub anchor_amplitudes: &'o mut [u32],
    pub edges: &'s mut [ArrangementSubedgeSlot],
    pub atom_offsets: &'s mut [usize],
    pub left_next: &'s mut [usize],
    pub right_next: &'s mut [usize],
    pub left_cycles: &'s mut [usize],
    pub cycle_starts: &'s mut [usize],
    pub vertex_components: &'s mut [usize],
    pub components: &'s mut [ArrangementComponent],
    pub queue: &'w mut [usize],
    pub workspace: &'w mut [u32],
}
