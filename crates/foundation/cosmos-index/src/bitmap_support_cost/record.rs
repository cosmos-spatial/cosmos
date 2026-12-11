/// 具名u8位图检查所需低层控制链的完整数值报价；单位为字节。
///
/// 记录没有owner、状态或权限，构造数值不证明实际存储/初始化/检查正确。
/// 消费者仍须计自己的完整父帧及同时存活对象，不提供Default或未知转零。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct U8BitmapCheckSupportCosts {
    /// bitmap_storage_bytes的完整执行链，不包含调用者或真实位图存储。
    pub bytes: u64,
    /// Bitmap<Dirty>::prepare完整链，含失败tuple及原u8 Loan；不包含取得loan。
    pub prepare: u64,
    /// Bitmap::reset完整链，含失败tuple及Dirty；不包含调用者或真实申请。
    pub reset: u64,
    /// Bitmap<Ready>::mark完整链，保持原首次/重复分类，不编码分类数值。
    pub mark: u64,
    /// BufferLayout<u8>::for_capacity与allocation_bytes两完整链的max。
    pub layout: u64,
    /// two_buffer_control_cost::<u8>执行报价，复用旧查询单一公式；
    /// 不表示其返回E03B所覆盖的实际申请/释放已经执行或获准。
    pub two_buffer_cost_query: u64,
}
