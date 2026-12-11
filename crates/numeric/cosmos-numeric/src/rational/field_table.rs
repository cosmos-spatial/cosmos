//! 动态槽数、统一字宽的规范有理系数表。

use super::RationalRef;
use crate::{IntegerSign, RationalSlot, common::observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

const NEGATIVE: u32 = 1 << 31;
const INCOMPLETE: u32 = u32::MAX;

/// 独占借用定宽槽，每槽保存带符号分子长度、分母长度和两个初始化字区。
/// 有效前缀只由规范值的完整复制建立。取消中断复制后，对应槽不可读，直到重写成功。
pub struct FieldTable<'a> {
    words: &'a mut [u32],
    stride: usize,
    width: usize,
}

impl<'a> FieldTable<'a> {
    /// 受检计算容量，含每个系数的两个描述字。宽度为每个幅值的字数。
    pub fn words(count: usize, width: usize) -> Result<usize> {
        if width == 0 || width >= (NEGATIVE - 1) as usize {
            return Err(short());
        }
        count.checked_mul(2 * width + 2).ok_or_else(short)
    }

    /// 借出所需的前缀并建立规范零槽。只写描述字，O(count)，逐槽检查取消。
    pub fn new(
        buffer: &'a mut [u32],
        count: usize,
        width: usize,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe(cancel)?;
        let size = Self::words(count, width)?;
        let words = buffer.get_mut(..size).ok_or_else(short)?;
        let stride = 2 * width + 2;
        for slot in words.chunks_exact_mut(stride) {
            observe(cancel)?;
            slot[0] = 0;
        }
        Ok(Self { words, stride, width })
    }

    /// 槽数，含尚未赋值的零槽。
    pub fn capacity(&self) -> usize {
        self.words.len() / self.stride
    }

    /// 将槽置为规范零。只写描述字，不读取旧幅值。
    pub fn clear(&mut self, index: usize, cancel: CancellationToken<'_>) -> Result<()> {
        observe(cancel)?;
        self.slot_mut(index)?[0] = 0;
        Ok(())
    }

    /// 整体复制一个规范有理数。失败时可能毒化本槽，容量不足在改写前返回。
    /// O(有效分子字数 + 有效分母字数)，复制沿既有有理数取消点。
    pub fn set(
        &mut self,
        index: usize,
        value: &RationalRef<'_, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        observe(cancel)?;
        let sign = value.numerator().sign();
        if matches!(sign, IntegerSign::Zero) {
            return self.clear(index, cancel);
        }
        let n = value.numerator().magnitude().limbs().len();
        let d = value.denominator().limbs().len();
        let width = self.width;
        if n > width || d > width {
            return Err(short());
        }
        let (meta, values) = self.slot_mut(index)?.split_at_mut(2);
        let (numerator, denominator) = values.split_at_mut(width);
        meta[0] = INCOMPLETE;
        value.copy_to(RationalSlot { numerator, denominator }, cancel)?;
        meta[1] = d as u32;
        meta[0] = n as u32 | if matches!(sign, IntegerSign::Negative) { NEGATIVE } else { 0 };
        Ok(())
    }

    /// 重借一个完整有效槽。O(1)，结果寿命依赖表，未完成槽返回错误。
    pub fn get(&self, index: usize, cancel: CancellationToken<'_>) -> Result<RationalRef<'_, '_>> {
        observe(cancel)?;
        if index >= self.capacity() {
            return Err(Error::new(ErrorCode::ResultIndexOutOfRange));
        }
        let start = index * self.stride;
        let slot = &self.words[start..start + self.stride];
        let signed = slot[0];
        if signed == INCOMPLETE {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        if signed == 0 {
            return crate::field_integer(IntegerSign::Zero, &[], cancel);
        }
        let sign = if signed & NEGATIVE == 0 { IntegerSign::Positive } else { IntegerSign::Negative };
        super::read_table_prefix(
            sign,
            &slot[2..2 + (signed & !NEGATIVE) as usize],
            &slot[2 + self.width..2 + self.width + slot[1] as usize],
            cancel,
        )
    }

    fn slot_mut(&mut self, index: usize) -> Result<&mut [u32]> {
        if index >= self.capacity() {
            return Err(Error::new(ErrorCode::ResultIndexOutOfRange));
        }
        let start = index * self.stride;
        Ok(&mut self.words[start..start + self.stride])
    }
}

fn short() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}
