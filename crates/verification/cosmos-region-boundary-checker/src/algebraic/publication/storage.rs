use cosmos_memory::SharedBuffer;

/// 单个已发布载荷的解释。代数空集无动态分配。
pub(super) enum Storage {
    Empty,
    /// 已检规范凸点环，可生成紧凑外扩边界或直接解释为零半径内缩边界。
    ConvexRing(SharedBuffer<u64>),
    Inset(SharedBuffer<u64>),
    General(SharedBuffer<u32>),
}
