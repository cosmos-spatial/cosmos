use cosmos_foundation::{Error, ErrorCode, Result};
use crate::common::read64;
use super::SourceTreeCandidateView;

impl<K> SourceTreeCandidateView<'_, '_, '_, K> {
    /// 私有起点只允许左右包装提供0或N；先核 node<N 再合成绝对位置。
    ///
    /// 布局已证明2N完整容量可表示，所以 start+node<2N 且不溢出；共同read64
    /// 仍做最终受检读取。空例、node=N和usize::MAX均先返回IIV。O(1)，无申请、
    /// 取消扫描、回调或写入；原始整数不表示树检查成功。
    fn read_column(&self, node: usize, start: usize) -> Result<u64> {
        let layout_ref = &self.layout;
        let count = layout_ref.node_count();
        let invalid = node >= count;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let absolute = start + node;
        let packed = self.packed;
        read64(packed, absolute)
    }

    /// 精确读取左孩子/源号原值；node越界为IIV，O(1)，不检查其语义。
    /// 无申请、回调或共享写入，生命周期由原始只读借用保持。
    pub fn left_or_source_value(&self, node: usize) -> Result<u64> {
        let start = 0;
        self.read_column(node, start)
    }

    /// 精确读取右列原值；node越界为IIV，O(1)，不将0解释为已认证叶。
    /// 无申请、回调或共享写入，生命周期由原始只读借用保持。
    pub fn right_value(&self, node: usize) -> Result<u64> {
        let start = self.layout.right_start;
        self.read_column(node, start)
    }
}
