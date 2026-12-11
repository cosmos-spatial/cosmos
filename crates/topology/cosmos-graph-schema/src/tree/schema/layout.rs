use cosmos_foundation::Result;
use cosmos_memory::BufferLayout;
use crate::common::{add64, to_usize};
use super::SourceTreeLayout;

impl SourceTreeLayout {
    /// 受检形成 N 和 2N 的唯一请求；空来源产生零容量。
    ///
    /// 非空时先证明 n>0 才减一；任何求和、平台尺寸或机器转换不可表示均为
    /// RepresentationCapacityExceeded。成功后两列相邻、不重叠，完整容量
    /// 可表示于 usize 且字节不超过 isize::MAX。O(1) 时间/控制空间，无申请、
    /// 回调或共享写入；不保证实际分配成功，不检查树内容。
    pub fn new(n: u64) -> Result<Self> {
        let mut nodes = 0;
        let nonempty = n != 0;
        if nonempty {
            let prior = n - 1;
            let counted = add64(n, prior);
            nodes = counted?;
        }
        let totaled = add64(nodes, nodes);
        let total = totaled?;
        let requested = BufferLayout::for_capacity(total);
        let allocation = requested?;
        let converted = to_usize(nodes);
        let right_start = converted?;
        let assembled = Self { right_start, allocation };
        Ok(assembled)
    }

    /// 节点数只取唯一列起点，O(1)，不形成平行权威。
    pub fn node_count(&self) -> usize { self.right_start }

    /// 完整字数只委托唯一请求容量，O(1)。
    pub fn element_count(&self) -> usize { self.allocation.capacity() }

    /// 按值复制同一请求；O(1)，无申请、拥有或账目变化。
    pub fn allocation_layout(&self) -> BufferLayout<u64> { self.allocation }
}
