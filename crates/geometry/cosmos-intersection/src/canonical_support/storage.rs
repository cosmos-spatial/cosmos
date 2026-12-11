use crate::ExactPoint;

/// 调用方独占、完整初始化的槽。使用前缀和幅值布局由同批 capacity 给出。
/// 点槽直接借锚点幅值，活结果期间须保留两者。原子排序和工作幅值只在调用内借用。
pub struct CanonicalSupportStorage<'s, 'w, 'anchor> {
    pub points: &'s mut [CanonicalPointSlot<'anchor>],
    pub vertex_order: &'s mut [usize],
    pub edges: &'s mut [CanonicalEdgeSlot],
    pub pieces: &'s mut [SupportPieceSlot],
    pub atom_order: &'w mut [usize],
    pub workspace: &'w mut [u32],
    pub anchor_amplitudes: &'anchor mut [u32],
}

/// 幅值独立、按同批位置寻址的点槽。每次派生先清除使用前缀。
#[derive(Default)]
pub struct CanonicalPointSlot<'anchor> {
    pub(super) anchor: Option<ExactPoint<'anchor>>,
    pub(super) degree: u8,
    pub(super) first_carrier: usize,
    pub(super) keep: bool,
    pub(super) rank: usize,
}

impl CanonicalPointSlot<'_> {
    pub(super) fn required(&self) -> bool {
        self.keep || matches!(self.degree, 1 | 3)
    }
}

/// 成功值中的闭片段槽。范围内的子区间按片段参考方向连续分解。
#[derive(Clone, Copy, Default)]
pub struct CanonicalEdgeSlot {
    pub(super) endpoints: [usize; 2],
    pub(super) carrier: usize,
    pub(super) first_piece: usize,
    pub(super) end_piece: usize,
}

/// 与一条原子开边关联的闭子区间，内部继承该原子边的覆盖。
#[derive(Clone, Copy, Default)]
pub struct SupportPieceSlot {
    pub(super) endpoints: [usize; 2],
    pub(super) atom: usize,
}
