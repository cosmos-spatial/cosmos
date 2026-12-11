use cosmos_foundation::Result;
use cosmos_memory::BufferLayout;
use crate::common::{add64, to_usize, read64};
use super::boundaries::write_boundary;

/// 固定23段的唯一分区与完整申请事实；边界由段长受检累加，无重复形状字段。
/// 复制布局不复制owner、域或资格。空图八字；r不决定容量且不要求转usize。
#[derive(Clone, Copy)]
pub struct DirectedRenumberedGraphLayout {
    pub(super) boundaries: [usize; 24],
    pub(super) allocation: BufferLayout<u64>,
}
impl DirectedRenumberedGraphLayout {
    /// 逐项受检形成全部相邻区间；不可表示返回容量错误，无部分布局。
    /// 时间/控制O(1)，完整数组作为控制对象计费；精确整数，无申请或共享写。
    pub fn new(n: u64, m: u64, lv: u64, le: u64) -> Result<Self> {
        let mut numeric = add64(n, 1); let n1 = numeric?;
        numeric = add64(m, 1); let m1 = numeric?;
        let lengths = [2, m, m, n1, m, 3, n, n, m, m, n, n, n, m, m, m, n1, lv, m1, le, m, n, n];
        let lengths_ref: &[u64] = &lengths;
        let mut boundaries = [0_usize; 24]; let bounds_ref: &mut [usize] = &mut boundaries;
        let mut total = 0; let mut at = 0; let mut next; let mut length;
        let mut converted; let mut machine; let mut operation;
        while at < 23 {
            numeric = read64(lengths_ref, at); length = numeric?;
            numeric = add64(total, length); total = numeric?;
            converted = to_usize(total); machine = converted?;
            next = at + 1; operation = write_boundary(bounds_ref, next, machine); operation?;
            at = next;
        }
        let planned = BufferLayout::for_capacity(total); let allocation = planned?;
        let assembled = Self { boundaries, allocation }; Ok(assembled)
    }
    pub fn element_count(&self) -> usize { let allocation = &self.allocation; allocation.capacity() }
    pub fn allocation_layout(&self) -> BufferLayout<u64> { self.allocation }
}
