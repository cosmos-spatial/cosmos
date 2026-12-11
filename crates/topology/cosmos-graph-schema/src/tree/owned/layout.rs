use cosmos_foundation::Result;
use cosmos_memory::BufferLayout;
use crate::{SourceTreeLayout, common::{add64, to_u64, to_usize}};
use super::OwnedSourceTreeLayout;
impl OwnedSourceTreeLayout {
    /// 受检形成 [n,keys,left,right] 完整请求；n=0 仍为一字。
    /// 复用实际旧树布局，任何转换/加法/平台尺寸失败为容量错误；O(1)，
    /// 无申请、共享写或身份事实，不以 5n-1 的先溢出公式替代受检规划。
    pub fn new(n: u64) -> Result<Self> {
        let requested_tree = SourceTreeLayout::new(n);
        let tree = requested_tree?;
        let tree_ref = &tree;
        let tree_words = tree_ref.element_count();
        let converted = to_u64(tree_words);
        let tree_words64 = converted?;
        let mut numeric = add64(1, n);
        let tree_start64 = numeric?;
        numeric = add64(tree_start64, tree_words64);
        let total64 = numeric?;
        let requested = BufferLayout::for_capacity(total64);
        let allocation = requested?;
        let converted_start = to_usize(tree_start64);
        let tree_start = converted_start?;
        let assembled = Self { tree_start, allocation };
        Ok(assembled)
    }
    /// 从唯一布局返回树起点；O(1)，无副作用。
    pub fn tree_start(&self) -> usize { self.tree_start }
    /// 完整字数仅取唯一申请；O(1)，无副作用。
    pub fn element_count(&self) -> usize {
        let allocation = &self.allocation;
        allocation.capacity()
    }
    /// 按值复制完整请求，不转移载荷或取得准入；O(1)。
    pub fn allocation_layout(&self) -> BufferLayout<u64> { self.allocation }
}
