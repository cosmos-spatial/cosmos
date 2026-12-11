mod sealed {
    pub trait Sealed {}

    impl Sealed for u8 {}
    impl Sealed for u32 {}
    impl Sealed for u64 {}
}

/// 封闭的轻量缓冲元素，仅支持 u8、u32、u64。
///
/// 值复制、写入和结束寿命无分配、panic、Drop 或内部可变性；不允许外部
/// 扩展或回调。所有位模式合法仍不允许读取未初始化的 MaybeUninit 槽。
pub trait BufferElement: sealed::Sealed + Copy {}

impl BufferElement for u8 {}
impl BufferElement for u32 {}
impl BufferElement for u64 {}
