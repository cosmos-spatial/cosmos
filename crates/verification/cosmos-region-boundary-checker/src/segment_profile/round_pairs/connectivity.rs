/// 分组时所取的平面集合。两种情况都忽略空材料。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoundSupportConnectivity {
    /// 闭材料的并集。孤立点接触也能连通。
    Closed,
    /// 闭材料先取并集再取内部。共享非零曲段可连通，只有孤立点接触时不能直接连通。
    UnionInterior,
}
