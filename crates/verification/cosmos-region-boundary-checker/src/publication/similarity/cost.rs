/// 同一次同步变换的受控工作集测量。结果释放不访问原调用账目。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionSimilarityCost {
    /// 源和参数的账面借用字节，含固定的取消状态预留。
    pub borrowed_bytes: u64,
    /// 本次账面受控高水，包含借用、固定控制、同时存活的动态存储及申请预留。
    pub peak_controlled_bytes: u64,
    /// 返回结果的动态载荷及共享控制块分配字节。
    pub result_allocation_bytes: u64,
}
