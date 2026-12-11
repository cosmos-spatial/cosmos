use core::marker::PhantomData;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::checked_u64_to_usize;
use crate::{Dirty, LoanBuffer, MarkOutcome, Ready};

fn invariant() -> Error { Error::new(ErrorCode::InternalInvariantViolation) }
fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
/// 返回有效位所需的最小字节数，不形成Layout或签发初始化权限。
///
/// 输入为完整u64位数，允许零；受检换算usize失败时返回表示容量错误。
/// 不申请、读取或清零位图，不改变owner或Dirty/Ready状态。时间和辅助空间
/// O(1)，使用精确整数；无回调、借用逃逸或共享可写状态。
pub fn bitmap_storage_bytes(bits: u64) -> Result<usize> {
    // 商至多u64::MAX/8，补一不会溢出，不先计算bits+7。
    checked_u64_to_usize(bits / 8 + u64::from(bits % 8 != 0)).ok_or_else(capacity)
}

/// 独占借用位图；bits只定义有效域，初始化长度始终由同一loan的owner维护。
///
/// Dirty禁止读取；完整清零后才形成Ready。无隐藏申请、回调、Drop回写或
/// 并发可变共享。forget最多结束包装管理，不丢失已写初始化前缀。
pub struct Bitmap<'a, State> {
    loan: LoanBuffer<'a, u8>,
    bits: u64,
    state: PhantomData<State>,
}

impl<'a> Bitmap<'a, Dirty> {
    /// 核对有效字节容量后返回Dirty；失败归还原loan，原前缀和值保持。
    /// O(1)时间/空间，不读取旧位、不分配，允许零位及可表示u64逻辑域。
    pub fn prepare(loan: LoanBuffer<'a, u8>, bits: u64) -> core::result::Result<Self, (Error, LoanBuffer<'a, u8>)> {
        match bitmap_storage_bytes(bits) {
            Ok(target) if target <= loan.capacity() => Ok(Self { loan, bits, state: PhantomData }),
            Ok(_) => Err((capacity(), loan)),
            Err(error) => Err((error, loan)),
        }
    }

    /// 生产reset与取消验证共用的步进；入口先取消，每次至多清零256字节。
    /// cursor只记录已完成工作，不取代owner初始化长度；旧前缀原位写，
    /// 新前缀append后即记账，故所有失败/forget出口仍可安全回收。
    fn reset_step(&mut self, cursor: &mut usize, cancel: CancellationToken<'_>) -> Result<()> {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        let target = bitmap_storage_bytes(self.bits)?;
        if *cursor > target { return Err(invariant()); }
        let end = *cursor + core::cmp::min(target - *cursor, 256);
        while *cursor < end {
            if *cursor < self.loan.len() {
                self.loan.as_mut_slice()[*cursor] = 0;
            } else {
                self.loan.append(0)?;
            }
            *cursor += 1;
        }
        Ok(())
    }
}

impl<'a, State> Bitmap<'a, State> {
    /// 有效位数，O(1)，不表示本轮完成覆盖。
    pub fn len(&self) -> u64 { self.bits }
    /// 有效域是否为空，O(1)。
    pub fn is_empty(&self) -> bool { self.bits == 0 }

    /// 重新解释有效位数；成功必为Dirty，容量不足返回原完整状态和值。
    /// O(1)，不清零、不读取/释放旧尾、不申请；缩小再扩大仍须完整reset。
    pub fn restart(self, bits: u64) -> core::result::Result<Bitmap<'a, Dirty>, (Error, Self)> {
        match bitmap_storage_bytes(bits) {
            Ok(target) if target <= self.loan.capacity() => Ok(Bitmap { loan: self.loan, bits, state: PhantomData }),
            Ok(_) => Err((capacity(), self)),
            Err(error) => Err((error, self)),
        }
    }

    /// 从有效区起点完整清零才签发Ready；入口及每段先观察取消。
    ///
    /// 失败返回Dirty和准确owner前缀；重试重新清零整个有效域，成功后才
    /// 截短到有效字节数。时间O(ceil(bits/8))，空间O(1)，无申请/回调；
    /// 每段至多256字节，该界不表示毫秒或平台响应时间。
    pub fn reset(self, cancel: CancellationToken<'_>) -> core::result::Result<Bitmap<'a, Ready>, (Error, Bitmap<'a, Dirty>)> {
        let mut dirty = Bitmap { loan: self.loan, bits: self.bits, state: PhantomData::<Dirty> };
        let mut cursor = 0;
        loop {
            if let Err(error) = dirty.reset_step(&mut cursor, cancel) { return Err((error, dirty)); }
            // prepare/restart已证明字节数可表示，reset_step成功又重复核验。
            let target = match bitmap_storage_bytes(dirty.bits) { Ok(value) => value, Err(error) => return Err((error, dirty)) };
            if cursor == target {
                if let Err(error) = dirty.loan.truncate(target) { return Err((error, dirty)); }
                return Ok(Bitmap { loan: dirty.loan, bits: dirty.bits, state: PhantomData });
            }
        }
    }
}

impl Bitmap<'_, Ready> {
    /// 在有效位内精确读取；先核index<bits再换算，越界IIV，O(1)。
    pub fn test(&self, index: u64) -> Result<bool> {
        if index >= self.bits { return Err(invariant()); }
        let byte = checked_u64_to_usize(index / 8).ok_or_else(capacity)?;
        Ok(self.loan.as_slice()[byte] & (1u8 << (index % 8)) != 0)
    }

    /// 只置指定有效位，返回首次/重复分类；越界IIV且保持，O(1)。
    /// Ready归纳保证字节已初始化；无分配/回调及并发共享写。
    pub fn mark(&mut self, index: u64) -> Result<MarkOutcome> {
        if index >= self.bits { return Err(invariant()); }
        let byte = checked_u64_to_usize(index / 8).ok_or_else(capacity)?;
        let mask = 1u8 << (index % 8);
        let old = self.loan.as_slice()[byte];
        self.loan.as_mut_slice()[byte] = old | mask;
        Ok(if old & mask == 0 { MarkOutcome::FirstMarked } else { MarkOutcome::AlreadyMarked })
    }

    /// 一段可靠覆盖检查；每段先取消，至多256字节，尾部无效位不参与。
    /// false只来自已读有效零位；true仅表示该段全1，外层负责扫完整域。
    fn scan_step(&self, cursor: &mut usize, cancel: CancellationToken<'_>) -> Result<bool> {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        let target = bitmap_storage_bytes(self.bits)?;
        if *cursor > target { return Err(invariant()); }
        let end = *cursor + core::cmp::min(target - *cursor, 256);
        while *cursor < end {
            let mask = if *cursor == target - 1 && self.bits % 8 != 0 { (1u8 << (self.bits % 8)) - 1 } else { u8::MAX };
            if self.loan.as_slice()[*cursor] & mask != mask { return Ok(false); }
            *cursor += 1;
        }
        Ok(true)
    }

    /// 完整有效域均已标记才返回true；空域未取消时true，入口取消优先。
    /// 取消返回Cancelled并保留Ready与全部位，不能转成false或完成。
    /// 时间O(ceil(bits/8))、空间O(1)，无申请/回调；不证明输入扫描或几何正确。
    pub fn all_marked(&self, cancel: CancellationToken<'_>) -> Result<bool> {
        let mut cursor = 0;
        loop {
            if !self.scan_step(&mut cursor, cancel)? { return Ok(false); }
            if cursor == bitmap_storage_bytes(self.bits)? { return Ok(true); }
        }
    }
}

#[cfg(test)]
#[path = "bitmap_contract.rs"]
mod contract;
