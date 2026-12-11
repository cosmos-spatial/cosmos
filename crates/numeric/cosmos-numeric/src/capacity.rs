//! 数学位容量到唯一 Memory 布局工厂的受检规划，不承诺可以申请。

use cosmos_foundation::{Error, ErrorCode, Result, checked::checked_ceil_div};
use cosmos_memory::BufferLayout;

/// 正数数学位上限及其取整后的 u32 完整布局；字段私有、不拥有存储。
/// 尾部取整仅提供机器容量，不增加 max_bits 的数学许可。
pub struct NaturalCapacity {
    max_bits: u64,
    allocation: BufferLayout<u32>,
}

impl NaturalCapacity {
    /// 为正数 max_bits 规划 ceil(max_bits/32) 字，0 返回空上下文 IIV。
    /// 不先加 31；受检取整失败为表示容量错误，Memory 工厂原错误保持。
    /// 固定 O(1) 时间/空间，无申请、取消、共享可写状态或生命周期前件。
    /// 成功只证明布局可表示，不证明实际分配或上游算术完成。
    pub fn for_max_bits(max_bits: u64) -> Result<Self> {
        let invalid = max_bits == 0;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let rounded = checked_ceil_div(max_bits, 32);
        let limbs = match rounded {
            Some(limbs) => limbs,
            None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
        };
        let planned = BufferLayout::<u32>::for_capacity(limbs);
        let allocation = match planned { Ok(allocation) => allocation, Err(error) => return Err(error) };
        let assembled = Self { max_bits, allocation };
        Ok(assembled)
    }

    /// 读取原数学位上限，O(1)，不受取整尾部影响。
    pub fn max_bits(&self) -> u64 { self.max_bits }

    /// 读取真实完整字容量，O(1)，沿唯一 BufferLayout 来源，不取得存储。
    pub fn limb_capacity(&self) -> usize {
        let allocation = &self.allocation;
        allocation.capacity()
    }

    /// 按值复制既有布局，不调用 clone、不取得存储；O(1)，无共享写。
    pub fn allocation_layout(&self) -> BufferLayout<u32> { self.allocation }
}
