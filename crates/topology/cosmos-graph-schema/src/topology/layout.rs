use cosmos_foundation::Result;
use cosmos_memory::BufferLayout;
use crate::common::{add64, to_usize};

/// 单块 u64 布局 [n,m,s[m],t[m],offsets[n+1],out_edge_ids[m]] 的请求事实。
///
/// 私有起点及唯一 allocation 共同定义全部相邻、不交叠区间。可复制不代表
/// 拥有存储、准入或结构正确性；增加列须另建具名布局，不忽略尾随字。
#[derive(Clone, Copy)]
pub struct DirectedTopologyCsrLayout {
    pub(super) target_start: usize,
    pub(super) offsets_start: usize,
    pub(super) out_edges_start: usize,
    pub(super) allocation: BufferLayout<u64>,
}

impl DirectedTopologyCsrLayout {
    /// 逐项受检计算 n+3m+3 和三起点，再使用唯一 BufferLayout 工厂。
    /// 空图需要三个字；任何加法、请求或机器转换失败返回容量错误。
    /// 成功保证所有起点及区间终点不超过完整容量。O(1)，无申请、回调、
    /// panic 或共享状态；整数计算精确，不把逻辑域可表示视为可分配。
    pub fn new(n: u64, m: u64) -> Result<Self> {
        let mut numeric = add64(n, 1);
        let offset_count = numeric?;
        numeric = add64(2, m);
        let target_start = numeric?;
        numeric = add64(target_start, m);
        let offsets_start = numeric?;
        numeric = add64(offsets_start, offset_count);
        let out_edges_start = numeric?;
        numeric = add64(out_edges_start, m);
        let total = numeric?;
        let requested = BufferLayout::for_capacity(total);
        let allocation = requested?;
        let mut converted = to_usize(target_start);
        let target_start = converted?;
        converted = to_usize(offsets_start);
        let offsets_start = converted?;
        converted = to_usize(out_edges_start);
        let out_edges_start = converted?;
        let assembled = Self { target_start, offsets_start, out_edges_start, allocation };
        Ok(assembled)
    }

    /// 完整字数仅委托唯一 allocation.capacity；O(1)，不形成第二真值。
    pub fn element_count(&self) -> usize { self.allocation.capacity() }

    /// 按值复制同一完整请求事实；O(1)，不取得存储或账目责任。
    pub fn allocation_layout(&self) -> BufferLayout<u64> { self.allocation }
}
