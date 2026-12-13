/// 连通查询的附加载荷。分类和参考点目录始终使用原直径，限距只作用于附表。
#[derive(Clone,Copy)]
pub(super) enum Query {
    Placement,
    Trace,
    Gaps(u32),
    /// 仅用于异宽支撑的逐原边限距表。
    Clearances(u32),
}
