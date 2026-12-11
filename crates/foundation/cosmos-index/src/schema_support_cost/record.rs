/// 具名u64 schema可复用的低层控制链上界；各字段单位为字节。
///
/// 仅覆盖下列实际链。记录为可读数值，不是资源准入、费用责任或认证凭据；
/// 自造记录不证明实际调用受覆盖。新父帧仍须独立计入H+max，多个同时存活
/// 对象不能分摊同一报价。不提供Default，不把未知结果改成零。
pub struct U64SchemaSupportCosts {
    /// Error.new、token/observe、read_u64、两种Index整数转换及base转换、
    /// checked_add/mul/sub、slice.len、size_of::<u64>、完整Option<u64>.ok_or。
    /// 不包含新schema函数的参数、局部、返回及传播Error或任意比较器。
    pub scalar: u64,
    /// Domain<V>/Domain<E>各自new、len、position、resolve完整链，含Position及ptr.eq；
    /// 不包含Source或图包装父帧、其他域操作。
    pub domain: u64,
    /// BufferLayout<u64>::for_capacity、capacity、allocation_bytes；
    /// 不包含实际申请、账目或其他元素类型。
    pub layout: u64,
    /// LoanBuffer<u64>::len、append、as_slice；不包含取得loan、owner、
    /// 外层循环/取消或实际释放。
    pub loan: u64,
    /// 既有two_buffer_control_cost::<u64>查询本身的执行链；不包含其返回费用
    /// 所覆盖的申请/释放活动、Runtime私有Book、账目或owner存储。
    pub two_buffer_cost_query: u64,
}
