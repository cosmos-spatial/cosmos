//! 固定 i128 输入的精确借用适配；不形成规范有理数或独立拥有结果。

use core::ops::RangeTo;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use crate::{IntegerRef, IntegerSign, integer_from_parts, natural_from_canonical_limbs};
use crate::common::{observe, write_u32};

/// 先观察取消，再识别普通入口的原始零分母；负且非零的分母仍然有效。
/// 已取消时原样返回观察错误；零分母为 ContractMismatch/InputValidation/None。
/// 不读取分子、不修改调用方状态，也不改变底层整数工厂的严格 IIV 合同。
/// 时间/空间 O(1)，无申请；token 只需在调用内存活，可共享取消状态。
pub(super) fn check_external_denominator(denominator: i128, cancel: CancellationToken<'_>) -> Result<()> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let zero = denominator == 0_i128;
    if !zero { return Ok(()); }
    let mut error = Error::new(ErrorCode::ContractMismatch);
    let stage = ErrorStage::InputValidation;
    let staged = Some(stage);
    error.stage = staged;
    Err(error)
}

/// 将完整 i128 域无损写入四个已初始化字，成功仅借 storage，不借原值或 token。
/// 入口、Natural 工厂、Integer 工厂顺序观察取消，任一错误立即原样返回。
/// 负值 v 先形成 -(v+1)，其范围为 0..=MAX；转 u128 后加一至多为 2^127。
/// 因此 MIN 也精确，零恰为 Zero 与空幅值；不对 MIN 直接取负或缩小合法域。
/// 写入的独占借用结束后才形成共享前缀；结果最后使用前数组必须存活且不可改写。
/// 失败不交付整数，私有数组可能已经写入，后继不得消费或从半值续跑。
/// 时间/额外空间 O(1)，四字有界段无独立取消点，无分配或共享可写状态。
pub(super) fn bind_i128<'a, 'c>(value: i128, storage: &'a mut [u32; 4], cancel: CancellationToken<'c>) -> Result<IntegerRef<'a>> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let zero = value == 0_i128;
    let negative = value < 0_i128;
    let sign = if zero { IntegerSign::Zero } else if negative { IntegerSign::Negative } else { IntegerSign::Positive };
    let magnitude = if negative {
        let incremented = value + 1_i128;
        let nonnegative = -incremented;
        let converted = nonnegative as u128;
        converted + 1_u128
    } else { value as u128 };
    let write_storage = &mut *storage;
    let filled = write_i128_magnitude(magnitude, write_storage);
    let used = match filled { Ok(used) => used, Err(error) => return Err(error) };
    let read_storage: &'a [u32; 4] = &*storage;
    let prefixed = i128_prefix(read_storage, used);
    let limbs = match prefixed { Ok(limbs) => limbs, Err(error) => return Err(error) };
    let natural_created = natural_from_canonical_limbs(limbs, cancel);
    let natural = match natural_created { Ok(natural) => natural, Err(error) => return Err(error) };
    let integer_created = integer_from_parts(sign, natural, cancel);
    integer_created
}

/// 完整展开任意 u128 幅值，四槽均覆写，返回最高非零字之后的位置，零返回 0。
/// 第 k 轮 remaining=floor(magnitude/2^(32k))；先 mask 再窄化，值保持精确。
/// index 只在 0..4 写入，next 在 1..=4；used 只在写成功且字非零后更新。
/// 已初始化的独占数组是唯一输出，尾部不会保留 dirty 字；写入错误原样返回。
/// 时间/空间 O(1)，无申请、取消参数或借用输出；失败数组不得作为数学值消费。
fn write_i128_magnitude(magnitude: u128, storage: &mut [u32; 4]) -> Result<usize> {
    let array_view = &mut *storage;
    let output: &mut [u32] = array_view;
    let mut remaining = magnitude;
    let mut index = 0_usize;
    let mut used = 0_usize;
    let mut has_slot = index < 4_usize;
    while has_slot {
        let masked = remaining & 0xffff_ffff_u128;
        let limb = masked as u32;
        let write_view = &mut *output;
        let written = write_u32(write_view, index, limb);
        match written { Ok(()) => (), Err(error) => return Err(error) }
        let nonzero = limb != 0_u32;
        let next = index + 1_usize;
        if nonzero { used = next; }
        let shifted = remaining >> 32_u32;
        remaining = shifted;
        index = next;
        has_slot = index < 4_usize;
    }
    Ok(used)
}

/// 从同一四字数组受检取得有效前缀；used>4 返回空上下文 IIV。
/// used=0 仍借该数组，不替换为全局空片；调用方另证前缀规范性。
/// 时间/空间 O(1)，无申请、写入或 panic；共享结果不能越过 backing 生命周期。
fn i128_prefix<'a>(storage: &'a [u32; 4], used: usize) -> Result<&'a [u32]> {
    let full_view: &'a [u32] = storage;
    let range: RangeTo<usize> = ..used;
    let found = <[u32]>::get(full_view, range);
    match found {
        Some(prefix) => Ok(prefix),
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}

#[cfg(test)]
mod contract;
